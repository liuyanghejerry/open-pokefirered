// Revision004: original-C alias-priority Seen correction; non-Seen endstate checks retained.
// Revision003: original6 PlaySE requests exclude LoopSeStop control logs; behavior expectations unchanged.
// Revision002 fixes real API references found by compile040; all original behavior assertions retained.
// Included as a child of game::tests; all later advancement uses physical
// keys and actual Game.update. Fixture edits occur only before its first update.
// to_save/load_save checks below are unit serialization, not platform SAVE QA.
use super::*;

fn fixture(moves: &[&str]) -> FireRedGame {
    let mut g = game_on("NavelRock_Summit", 9, 13);
    g.party = vec![firered_data::Mon::new(&g.pokedex, "MEWTWO", 100, moves)];
    g.bag.add("MASTER_BALL", 1);
    g.bag.add("POKE_DOLL", 1);
    g.player_name = "RED".into();
    g.trainer_id = 0x34567890;
    g
}

fn approach(g: &mut FireRedGame) {
    let stats = (g.game_stats.get("GAME_STAT_TOTAL_BATTLES"), g.game_stats.get("GAME_STAT_WILD_BATTLES"));
    let initially_seen=g.dex_seen.iter().any(|s|s=="HO_OH");
    let mut input = InputState::new();
    let mut script_seen = false;
    let mut camera_seen = false;
    let mut blur_seen = false;
    let mut flap_frames = Vec::new();
    let mut music_frames = Vec::new();
    let mut first_script_sprite_seen = false;
    let mut minimum_camera_y = 12;
    for _ in 0..4000 {
        input.begin_frame();
        for button in GbButton::ALL { input.release(button); }
        if !script_seen { input.press(GbButton::Up); }
        g.update(&input);
        script_seen |= g.script_run.as_ref().is_some_and(|r| r.label == "NavelRock_Summit_EventScript_HoOh");
        camera_seen |= g.camera_locked;
        for camera in g.camera_events.iter().filter(|camera| camera.active) {
            minimum_camera_y = minimum_camera_y.min(camera.current.1);
        }
        let events = g.sfx.fired_on(g.sfx.frame());
        for sound in &events {
            // PlaySE150 is a wing. m4aMPlayAllStop also logs an id150
            // LoopSeStop control event for the loaded song; it is not a flap.
            if sound.id == 150 && sound.source == crate::sfx::SfxSource::PlaySe {
                flap_frames.push(sound.frame);
            }
            if sound.id == firered_data::sfx::MUS_VS_LEGEND { music_frames.push(sound.frame); }
        }
        if events.iter().any(|sound| sound.id == 150) && flap_frames.len() == 1 {
            // Original: ScriptContext creates task+movements, RunTasks starts
            // its delay counter in this CB, then AnimateSprites begins delay16.
            assert_eq!(g.native_field_tasks.active_count(), 1);
            let index = g.npcs.iter().position(|npc| npc.sprite_name == "ho_oh").unwrap();
            let movement = g.movements.iter().chain(g.native_held_executors()).find(|movement| movement.target == Some(index)).unwrap();
            assert!(movement.started);
            assert_eq!(movement.cursor, 0);
            assert_eq!(movement.timer, 15);
            let before = (movement.timer, g.sfx.frame(), g.native_field_tasks.active_count());
            let mut fb = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160), Rgba::BLACK);
            g.draw(&mut fb);
            g.draw(&mut fb);
            let movement = g.movements.iter().chain(g.native_held_executors()).find(|movement| movement.target == Some(index)).unwrap();
            assert_eq!((movement.timer, g.sfx.frame(), g.native_field_tasks.active_count()), before, "draw cannot advance tasks/held movement");
            first_script_sprite_seen = true;
        }
        if let Some(intro) = &g.encounter_intro {
            assert_eq!(intro.transition, firered_data::battle_transition::Transition::Blur);
            assert_eq!(g.sfx.current_bgm(), Some(firered_data::sfx::MUS_VS_LEGEND), "CreateBattleStartTask starts BGM before the transition");
            assert_eq!(g.game_stats.get("GAME_STAT_TOTAL_BATTLES"), stats.0 + 1);
            assert_eq!(g.game_stats.get("GAME_STAT_WILD_BATTLES"), stats.1 + 1);
            blur_seen = true;
        }
        if g.battle.is_some() { break; }
        assert_eq!(g.dex_seen.iter().any(|s|s=="HO_OH"),initially_seen,"field/script/transition must not eagerly set Seen");
    }
    let b = g.battle.as_ref().unwrap_or_else(|| panic!("original approach did not reach battle: {}", g.debug_server_state()));
    assert!(script_seen && camera_seen && blur_seen && first_script_sprite_seen);
    assert_eq!(minimum_camera_y, 9, "original camera pan moves three tiles up from12");
    assert_eq!(flap_frames.len(), 6, "two immediate+two delayed wing sequences");
    for sequence in flap_frames.chunks_exact(3) {
        assert_eq!(sequence[1] - sequence[0], 34, "creation CB is the first task call");
        assert_eq!(sequence[2] - sequence[1], 35);
    }
    assert_eq!(music_frames.len(), 1, "battle init must not restart the legendary theme");
    assert!(music_frames[0] < g.sfx.frame());
    assert_eq!((b.enemy.species.as_str(), b.enemy.level), ("HO_OH",70));
    assert!(b.enemy.modern_fateful_encounter);
    assert_eq!(b.enemy.ot_name, g.player_name);
    assert_eq!(b.enemy.ot_id, g.trainer_id);
    assert_eq!(b.enemy.met_level,70);
    assert_eq!(b.enemy.met_place,"NAVEL ROCK");
    assert_eq!(b.enemy.met_game,firered_data::summary_egg::VERSION_FIRE_RED);
    assert_eq!(b.enemy.held_item,None);
    assert_eq!(b.ai_flags,7);
    assert!(b.trainer_id.is_none(), "legendary keeps wild identity and no trainer roster");
    assert_eq!(g.sfx.current_bgm(),Some(firered_data::sfx::MUS_VS_LEGEND));
    assert!(!g.camera_locked);
    assert_eq!(g.field_weather,0);
    assert_eq!(g.vars.get("VAR_TEMP_1"),1);
    assert!(g.has_flag("FLAG_SYS_SPECIAL_WILD_BATTLE"));
    assert_eq!(g.dex_seen.iter().any(|s|s=="HO_OH"),initially_seen,"admission precedes the actual DrawTrainers callback");
    idle_frames(g,1);
    assert_eq!(g.native_field_tasks.active_count(),0,"CB2_InitBattle resets field tasks");
    for _ in 0..1000 {
        if g.battle.as_ref().and_then(|b|b.single_opening_debug())
            .is_some_and(|o|o["stage"]=="DrawSummary") { break; }
        idle_frames(g,1);
    }
    assert_eq!(g.battle.as_ref().unwrap().single_opening_debug().unwrap()["stage"],"DrawSummary");
    assert!(g.dex_seen.iter().any(|s|s=="HO_OH"),"raw0x42000 hits original UNVEILED alias branch at DrawTrainers");
    assert_eq!(g.game_stats.get("GAME_STAT_TOTAL_BATTLES"),stats.0+1);
    assert_eq!(g.game_stats.get("GAME_STAT_WILD_BATTLES"),stats.1+1);
    // The retired manual story_battle field no longer exists.
}

fn settle_and_read(g: &mut FireRedGame) -> Vec<String> {
    let mut texts = Vec::new();
    for _ in 0..3000 {
        if let Some(dialogue) = &g.dialogue { texts.push(dialogue.text().to_string()); }
        if let Some(text) = field082_registered_text(g) { texts.push(text); }
        if g.script_run.is_none() && g.dialogue.is_none() && g.native_field_message.hidden() && g.field_fade_in.is_none() { return texts; }
        field082_text_step(g);
    }
    panic!("HoOh return script did not end: {}",g.debug_server_state());
}

fn absent_this_visit(g: &FireRedGame) {
    assert!(g.has_flag("FLAG_HIDE_HO_OH"));
    assert!(!on_field(g).any(|npc|npc.sprite_name=="ho_oh"));
    assert!(!g.has_flag("FLAG_SYS_SPECIAL_WILD_BATTLE"));
    assert!(!g.story_flags.iter().any(|flag|flag=="hooh_fought"));
    assert!(!g.notice.as_deref().is_some_and(|notice|notice.contains("Ghost")));
}

#[test]
fn hooh_native_coordinate_approach_and_task_sprite_order() {
    let mut g=fixture(&["PSYCHIC"]);approach(&mut g);
}

#[test]
fn hooh_native_coordinate_rejects_nonmatching_live_elevation() {
    let mut g=game_on("NavelRock_Summit",9,13);
    // Private fixture only: preserve native passability/metatile, replace
    // the two step tiles' elevation with2 before the first actual callback.
    for (x,y) in [(9,13),(9,12)] {
        let block=g.map.block_at(x,y);
        g.map.set_block(x,y,(block&0x0fff)|0x2000);
    }
    g.player_elevation=Some(firered_data::field_objects::FieldElevationSnapshot::from_template(2,(9,13)));
    let mut input=InputState::new();
    for _ in 0..120 {
        input.begin_frame();input.press(GbButton::Up);g.update(&input);
        if g.actor.tile()==(9,12){break;}
    }
    idle_frames(&mut g,24);
    assert_eq!(g.actor.tile(),(9,12));
    assert_eq!(g.player_elevation.as_ref().unwrap().current,2);
    assert!(g.script_run.is_none() && g.battle.is_none() && g.pending_encounter.is_none());
    assert_eq!(g.native_field_tasks.active_count(),0);
    assert_eq!(g.vars.get("VAR_TEMP_1"),0);
}

#[test]
fn hooh_native_no_manual_a_shortcut_at_old_object_tile() {
    let mut g=game_on("NavelRock_Summit",9,7);
    g.actor.set_facing(Direction::Up);
    tap_frame(&mut g,GbButton::A);idle_frames(&mut g,4);
    assert!(g.battle.is_none() && g.pending_encounter.is_none());
    assert!(!g.story_flags.iter().any(|flag|flag=="hooh_fought"));
    assert!(!g.dex_seen.iter().any(|species|species=="HO_OH"));
}

#[test]
fn hooh_native_intro_seen_then_caught_after_gotcha_ack_and_original_white_registration() {
    for national in [false,true] {
        let mut g=fixture(&["PSYCHIC"]);
        if national {
            // event_data.c EnableNationalPokedex writes all three components.
            g.national_dex_magic=0xb9;g.vars.set("VAR_NATIONAL_DEX",0x6258);g.set_flag("FLAG_SYS_NATIONAL_DEX");
        }
        let mail=serde_json::to_value(&g.native_mail).unwrap();
        let pc={let saved=g.to_save(); serde_json::to_value((&saved.pc_items,&saved.pc_boxes,&saved.pc_mons)).unwrap()};
        let ash=g.bag.count("SACRED_ASH");
        approach(&mut g);
        let original=g.battle.as_ref().unwrap().enemy.clone();
        battle_bag_use(&mut g,"MASTER_BALL");
        let mut gotcha_wait_seen=false;
        let mut gotcha_ack=false;
        let mut caught_after_ack=false;
        let mut registration_seen=false;
        for _ in 0..8000 {
            assert!(g.dex_seen.iter().any(|s|s=="HO_OH"));
            let caught_before=g.dex_caught.iter().any(|s|s=="HO_OH");
            let printer=g.battle.as_ref().and_then(|b|b.native_text_debug());
            let gotcha_wait=printer.as_ref().is_some_and(|p|p["string_id"]==267 && p["waiting_new_ab"]==true);
            if gotcha_wait {
                assert!(!caught_before,"trysetcaught follows Gotcha paragraph ACK");
                gotcha_wait_seen=true;
                let mut observed_input=InputState::new();
                observed_input.set_from_bitmask(current_raw_keys());
                if !observed_input.is_held(GbButton::B) {gotcha_ack=true;}
            }
            if !gotcha_ack {assert!(!caught_before,"Caught must not be eager at intro or during printing");}
            let previous_gate=g.battle.as_ref().and_then(|b|b.dex_registration_gate_state());
            let previous_info=g.battle.as_ref().and_then(|b|b.dex_info.as_ref())
                .map(|info|(info.screen.t,!info.fade.active()));
            mash_frame(&mut g,GbButton::B);
            let caught=g.dex_caught.iter().any(|s|s=="HO_OH");
            if caught && !caught_before {assert!(gotcha_wait_seen && gotcha_ack);caught_after_ack=true;}
            if national {
                let now=g.battle.as_ref().and_then(|b|b.dex_info.as_ref());
                if previous_info.is_some_and(|(t,_)|t==0)
                    && now.is_some_and(|info|info.screen.t==crate::battle::DexRegistration::WHITE_OUT) {
                    assert!(previous_info.unwrap().1,"RegisterScreen reads previous visible fade inactive");
                    registration_seen=true;
                }
            } else if let Some(now)=g.battle.as_ref().and_then(|b|b.dex_registration_gate_state()) {
                if now["registrations"].as_u64().unwrap()>previous_gate.as_ref()
                    .and_then(|gate|gate["registrations"].as_u64()).unwrap_or(0) {
                    let gate=previous_gate.expect("original nonKanto preNational owner");
                    assert_eq!(gate["state"],1);assert_eq!(gate["active"],false);
                    registration_seen=true;
                }
            }
            if g.battle.is_none(){break;}
        }
        assert!(g.battle.is_none() && gotcha_wait_seen && gotcha_ack && caught_after_ack && registration_seen);
        settle_and_read(&mut g);
        assert_eq!(g.battle_outcome,7);absent_this_visit(&g);
        assert!(g.has_flag("FLAG_FOUGHT_HO_OH"));assert!(!g.has_flag("FLAG_HO_OH_FLEW_AWAY"));
        assert_eq!(g.bag.count("MASTER_BALL"),0);assert_eq!(g.bag.count("SACRED_ASH"),ash);
        assert!(!g.has_flag("FLAG_HIDDEN_ITEM_NAVEL_ROCK_SUMMIT_SACRED_ASH"));
        assert_eq!(serde_json::to_value(&g.native_mail).unwrap(),mail);
        let actual_pc=g.to_save();
        assert_eq!(serde_json::to_value((&actual_pc.pc_items,&actual_pc.pc_boxes,&actual_pc.pc_mons)).unwrap(),pc);
        let mon=g.party.iter().find(|mon|mon.species=="HO_OH").expect("actual capture joins Party");
        assert_eq!((mon.personality,mon.ivs,mon.modern_fateful_encounter,mon.ot_id,mon.ot_name.as_str(),mon.met_level,mon.met_game,mon.met_location),
            (original.personality,original.ivs,true,original.ot_id,original.ot_name.as_str(),70,original.met_game,original.met_location));
        assert_eq!(mon.moves,original.moves);
        let full_mon=serde_json::to_value(mon).unwrap();
        let parsed=SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut continued=game_on("PalletTown",6,8);continued.load_save(&parsed);
        assert_eq!(serde_json::to_value(continued.party.iter().find(|mon|mon.species=="HO_OH").unwrap()).unwrap(),full_mon);
        assert!(continued.has_flag("FLAG_FOUGHT_HO_OH"));
        continued.enter_map("NavelRock_Summit",9,13);
        assert_eq!(continued.vars.get("VAR_TEMP_1"),1);
        assert!(continued.has_flag("FLAG_HIDE_HO_OH"));
    }
}

#[test]
fn hooh_native_caught_getter_checks_mirrors_then_intro_repairs_seen_before_snapshot() {
    for seen in [false,true] {
        let mut g=fixture(&["PSYCHIC"]);
        // Original2248-2255: owned1/seen0 fails GET_CAUGHT consistency;
        // owned1/seen1 passes in this collapsed model of the three Seen copies.
        g.dex_caught.push("HO_OH".into());
        if seen {g.dex_seen.push("HO_OH".into());}
        // Unit bridge probe before the first physical callback: preserve the
        // negative GET_CAUGHT mirror contract independently of the intro write.
        let mut probe=Battle::new(&g.pokedex,g.party.clone(),"HO_OH",70,0);
        FireRedGame::initialize_capture_dex(&mut probe, &g.dex_seen, &g.dex_caught);
        assert_eq!(probe.caught_new_dex,!seen);
        assert_eq!(probe.caught_species.contains(&"HO_OH".to_string()),seen);
        if !seen {approach(&mut g);} else {
            let mut input=InputState::new();
            for _ in 0..4000 {
                input.begin_frame();for key in GbButton::ALL {input.release(key);}
                if g.script_run.is_none(){input.press(GbButton::Up);}
                g.update(&input);if g.battle.is_some(){break;}
            }
            assert!(g.battle.is_some());
        }
        assert!(!g.battle.as_ref().unwrap().caught_new_dex,"intro Seen makes existing owned entry consistent before the capture snapshot");
        assert!(g.battle.as_ref().unwrap().caught_species.contains(&"HO_OH".to_string()));
        battle_bag_use(&mut g,"MASTER_BALL");
        let mut any_registration=false;
        for _ in 0..8000 {
            any_registration |= g.battle.as_ref().is_some_and(|b|b.dex_info.is_some());
            mash_frame(&mut g,GbButton::B);
            if g.battle.is_none(){break;}
        }
        assert!(g.battle.is_none());assert!(!any_registration,"effective caught is true after original intro Seen in both fixture cases");
        settle_and_read(&mut g);absent_this_visit(&g);
        assert!(g.has_flag("FLAG_FOUGHT_HO_OH"));
        assert!(g.party.iter().any(|mon|mon.species=="HO_OH" && mon.modern_fateful_encounter));
        assert!(g.to_save().dex_seen.iter().any(|s|s=="HO_OH"));
    }
}

#[test]
fn hooh_native_actual_knockout_flies_away_without_caught_flag() {
    let mut g=fixture(&["PSYCHIC"]);approach(&mut g);
    run_battle_to_completion(&mut g);
    let texts=settle_and_read(&mut g);
    assert_eq!(g.battle_outcome,1);absent_this_visit(&g);
    assert!(!g.has_flag("FLAG_FOUGHT_HO_OH"));assert!(g.has_flag("FLAG_HO_OH_FLEW_AWAY"));
    assert!(g.dex_seen.iter().any(|s|s=="HO_OH"));
    assert!(texts.iter().any(|text|text.contains("flew away")),"original MonFlewAway message: {texts:?}");
    g.enter_map("NavelRock_Summit",9,13);
    assert_eq!(g.vars.get("VAR_TEMP_1"),1);assert!(g.has_flag("FLAG_HIDE_HO_OH"));
    assert!(!on_field(&g).any(|npc|npc.sprite_name=="ho_oh"));
}

#[test]
fn hooh_native_actual_run_and_teleport_rearm_on_next_visit() {
    for teleport in [false,true] {
        let mut g=fixture(if teleport {&["TELEPORT"]} else {&["PSYCHIC"]});
        approach(&mut g);
        if teleport {choose_move(&mut g,0);} else {
            march_to_menu(&mut g);battle_action_to(&mut g,3);tap_frame(&mut g,GbButton::A);
        }
        run_battle_to_completion(&mut g);
        let texts=settle_and_read(&mut g);
        assert_eq!(g.battle_outcome,if teleport{5}else{4});absent_this_visit(&g);
        assert!(!g.has_flag("FLAG_FOUGHT_HO_OH") && !g.has_flag("FLAG_HO_OH_FLEW_AWAY"));
        assert!(g.dex_seen.iter().any(|s|s=="HO_OH"));
        assert!(texts.iter().any(|text|text.contains("flew away")));
        g.enter_map("NavelRock_Summit",9,13);
        assert_eq!(g.vars.get("VAR_TEMP_1"),0);assert!(!g.has_flag("FLAG_HIDE_HO_OH"));
        assert!(on_field(&g).any(|npc|npc.sprite_name=="ho_oh"));
    }
}

#[test]
fn hooh_native_actual_loss_selects_whiteout_before_summit_resume() {
    let mut g=game_on("NavelRock_Summit",9,13);
    g.party=vec![firered_data::Mon::new(&g.pokedex,"MAGIKARP",1,&["SPLASH"])];
    approach(&mut g);
    let old_sprites=g.object_sprite_ids;
    let mut reached=false;
    for _ in 0..8000 {
        mash_frame(&mut g,GbButton::A);
        if g.whiteout_blackout.is_some() {
            assert_eq!(g.battle_outcome,2);
            assert_eq!(g.object_sprite_ids,old_sprites,"defeat cannot reset/recreate Summit sprites through ResumeMap");
            assert!(g.has_flag("FLAG_SYS_SPECIAL_WILD_BATTLE"),"old map temp flag remains until real new-map ClearTempFieldEventData");
            assert!(!g.has_flag("FLAG_FOUGHT_HO_OH") && !g.has_flag("FLAG_HO_OH_FLEW_AWAY"));
            reached=true;break;
        }
    }
    assert!(reached,"natural battle loss reaches actual whiteout");
    idle_frames(&mut g,CB2_WHITEOUT_FRAMES+1);
    assert_ne!(g.map.name(),"NavelRock_Summit");
    assert!(!g.has_flag("FLAG_SYS_SPECIAL_WILD_BATTLE"));
    assert!(!g.has_flag("FLAG_FOUGHT_HO_OH") && !g.has_flag("FLAG_HO_OH_FLEW_AWAY"));
}
