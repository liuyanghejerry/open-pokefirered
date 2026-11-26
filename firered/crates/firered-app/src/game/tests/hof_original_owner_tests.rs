//! Independent Game-owner assertions bound to the compiled original C oracle.
use super::*;

#[test]
fn hof_original_entry_ribbons_first_stamp_and_revision_zero_event_policy_match_72_c_cases() {
    // The BPRE revision-0 reference does not execute the later Switch-only
    // REVISION >= 0xA block. This fixture is produced by compiling the whole
    // untouched original C function with -DREVISION=0, not by editing outputs.
    let csv=include_str!("../../../../../../assets/recreation-story-coverage/oracle/hof/revision-policy-001/entry-rev0.csv");
    let flags=["FLAG_SYS_GAME_CLEAR","FLAG_SYS_RIBBON_GET",
        "FLAG_ENABLE_SHIP_BIRTH_ISLAND","FLAG_RECEIVED_AURORA_TICKET",
        "FLAG_ENABLE_SHIP_NAVEL_ROCK","FLAG_RECEIVED_MYSTIC_TICKET"];
    let mut cases=0;
    for line in csv.lines().skip(1) {
        let r:Vec<u32>=line.split(',').map(|v|v.parse().unwrap()).collect();
        let mut game=FireRedGame::new("PokemonLeague_HallOfFame").unwrap();
        let base=Mon::new(&game.pokedex,"HORSEA",5,&["BUBBLE"]);
        game.party=(0..6).map(|slot| {
            let mut mon=base.clone();
            if r[1]&(1<<slot)==0 {mon.species.clear();}
            mon.is_egg=r[2]&(1<<slot)!=0;
            mon.champion_ribbon=r[3]&(1<<slot)!=0;
            mon.hp=0;
            mon
        }).collect();
        for flag in flags {game.clear_flag(flag);}
        game.set_flag_value("FLAG_SYS_GAME_CLEAR",r[4]!=0);
        game.hall_of_fame.push(vec![("HORSEA".into(),5)]);
        game.game_stats.set("GAME_STAT_FIRST_HOF_PLAY_TIME",r[5]);
        game.game_stats.set("GAME_STAT_RECEIVED_RIBBONS",0);
        game.game_stats.set("GAME_STAT_ENTERED_HOF",7);
        game.game_stats.set("GAME_STAT_SAVED_GAME",77);
        game.play_frames=(12*3600+34*60+56)*60;
        game.bag.slots.retain(|(name,_)|!matches!(name.as_str(),"AURORA_TICKET"|"MYSTIC_TICKET"));
        if r[6]!=0 {assert!(game.bag.add("AURORA_TICKET",1));}
        game.enter_hall_of_fame();
        let mask=game.party.iter().enumerate().fold(0,|mask,(slot,m)|mask|((m.champion_ribbon as u32)<<slot));
        assert_eq!(mask,r[8],"original ribbon mask case{}",r[0]);
        assert_eq!(game.hall_of_fame.len(),r[7] as usize,"original has-records policy case{}",r[0]);
        assert_eq!(game.game_stats.get("GAME_STAT_RECEIVED_RIBBONS"),r[9]);
        let bits=flags.iter().enumerate().fold(0u32,|bits,(index,flag)|
            bits|((game.has_flag(flag) as u32)<<index));
        assert_eq!(bits,r[10],"complete original entry flag bits case{}",r[0]);
        assert_eq!(u32::from(game.bag.count("AURORA_TICKET")),r[11]);
        assert_eq!(u32::from(game.bag.count("MYSTIC_TICKET")),r[12]);
        assert_eq!(game.game_stats.get("GAME_STAT_FIRST_HOF_PLAY_TIME"),r[16]);
        assert_eq!(game.game_stats.get("GAME_STAT_ENTERED_HOF"),7,"entry is before actual write");
        assert_eq!(game.game_stats.get("GAME_STAT_SAVED_GAME"),77);
        assert!(game.continue_game_warp_status);
        let warp=game.continue_game_warp.unwrap();
        // Original heal_locations.json row PALLET_TOWN is the outdoor fly/
        // Continue point (6,8); the independent whiteout house is (8,5).
        assert_eq!((warp.map(),warp.coords()),(Some("PalletTown"),(6,8)));
        assert!(game.hall_of_fame_screen.is_some());
        assert!(game.hof_test_saves.is_empty(),"no write before source registration task");
        cases+=1;
    }
    assert_eq!(cases,72);
}

#[test]
fn hof_continue_warp_fresh_map_drops_saved_view_objects_and_consumes_status_only_in_ram() {
    let old=FireRedGame::new("PokemonLeague_HallOfFame").unwrap();
    let mut saved=old.to_save();
    saved.continue_game_warp=Some(Default::default());
    saved.continue_game_warp_status=true;
    saved.last_heal=Some(("ViridianCity_PokemonCenter_1F".into(),7,4));
    saved.last_heal_warp=None;
    saved.object_copyable_movements=Some([3;16]);
    saved.object_jump_landing_disabled=Some([true;16]);
    saved.quest_log_object_components=Some([Some(firered_data::quest_log_objects::ObjectState {
        local_id:249,anim_id:123,x:30000,y:-30000,..Default::default()
    });16]);
    saved.vars.retain(|(name,_)|name!="VAR_TEMP_0");
    saved.vars.push(("VAR_TEMP_0".into(),0xbeef));
    let before=saved.to_json();
    let target_layout=FireRedGame::new("PalletTown").unwrap().to_save().map_layout_id;
    assert_ne!(saved.map_layout_id,target_layout,"source and target layouts really differ");
    let mut game=FireRedGame::new(&saved.map).unwrap();
    game.load_save(&saved);
    assert_eq!((game.map.name(),game.actor.tile()),("PalletTown",(6,8)));
    assert_eq!(game.to_save().map_layout_id,target_layout,"old HOF layout must not paint fresh Pallet");
    assert!(!game.continue_game_warp_status);
    assert!(game.continue_game_warp.is_some(),"status consumption leaves destination data");
    assert_eq!(game.last_heal.as_ref(),saved.last_heal.as_ref(),"continue warp is not lastHeal");
    assert_ne!(game.vars.get("VAR_TEMP_0"),0xbeef);
    assert!(game.object_copyable_movements.iter().all(|v|*v==0));
    assert!(game.object_jump_landing_disabled.iter().all(|v|!*v));
    assert!(!game.quest_log_object_components.iter().flatten().any(|o|o.local_id==249||o.anim_id==123));
    assert!(!game.npcs.iter().any(|n|n.active&&n.object_map=="PokemonLeague_HallOfFame"));
    assert_eq!(saved.to_json(),before,"load/consume must not mutate persisted input slot");
    assert!(game.hof_test_saves.is_empty());
    // A cold reset reads the still-persisted true status again until SAVE.
    let mut reset=FireRedGame::new(&saved.map).unwrap();reset.load_save(&saved);
    assert_eq!((reset.map.name(),reset.actor.tile()),("PalletTown",(6,8)));
}

#[test]
fn hof_legacy_full_count_migrates_before_new_50_record_cap_and_never_recounts_bank() {
    let old=FireRedGame::new("PalletTown").unwrap();
    let mut saved=old.to_save();
    saved.hall_of_fame=vec![vec![("HORSEA".into(),5)];200];
    saved.hall_of_fame_records.clear();
    saved.game_stats.retain(|(name,_)|name!="GAME_STAT_ENTERED_HOF");
    let mut game=FireRedGame::new("PalletTown").unwrap();game.load_save(&saved);
    assert_eq!(game.game_stats.get("GAME_STAT_ENTERED_HOF"),200);
    assert_eq!(game.hall_of_fame.len(),200,"load alone preserves old history payload");
    let new_mon=Mon::new(&game.pokedex,"HORSEA",6,&["BUBBLE"]);
    let team=firered_data::hall_of_fame::HallOfFameTeam::from_party(&[new_mon],&game.pokedex);
    firered_data::hall_of_fame::append_record(&mut game.hall_of_fame,&mut game.hall_of_fame_records,team);
    assert_eq!(game.hall_of_fame.len(),50);
    assert_eq!(game.hall_of_fame_records.len(),50);
    assert!(game.hall_of_fame_records[..49].iter().all(Option::is_none));
    let payload=game.hall_of_fame_save_payload();
    let state=SaveState::from_json(&payload).unwrap();
    assert_eq!(state.game_stats.iter().find(|(name,_)|name=="GAME_STAT_ENTERED_HOF").unwrap().1,201);
    let mut restored=FireRedGame::new("PalletTown").unwrap();restored.load_save(&state);
    assert_eq!(restored.game_stats.get("GAME_STAT_ENTERED_HOF"),201,"read native stat, not capped bank50");
    assert_eq!(restored.hall_of_fame.len(),50);
    saved.game_stats.push(("GAME_STAT_ENTERED_HOF".into(),777));
    restored.load_save(&saved);
    assert_eq!(restored.game_stats.get("GAME_STAT_ENTERED_HOF"),777,"explicit native count authoritative");
}

#[test]
fn hof_original_play_clock_counts_owned_callbacks_once_and_stops_at_native_max() {
    // Original play_time.c; independently executed by clock-rev0/rev10.csv.
    let max=(999u64*3600+59*60+59)*60+59;
    let mut game=FireRedGame::new("PokemonLeague_HallOfFame").unwrap();
    game.enter_hall_of_fame();
    game.play_frames=123;
    game.update_game_callback(&InputState::new());
    assert_eq!(game.play_frames,124,"HOF owned callback advances clock exactly once");
    game.play_frames=max-1;
    game.update_game_callback(&InputState::new());
    assert_eq!(game.play_frames,max);
    game.update_game_callback(&InputState::new());
    assert_eq!(game.play_frames,max,"MAXED_OUT remains999:59:59:59");
    assert!(game.hof_test_saves.is_empty(),"only the initial loader callbacks elapsed");
}

#[test]
fn hof_original_running_clock_boundary_rows_match_complete_original_c() {
    // clock.csv contains36 rows covering all three source counter states.
    // Game's running/clamped callback owner maps RUNNING rows and the valid
    // MAXED999 rows. STOPPED ownership (boot/title) is tested by that owner;
    // this test does not invent a stopped state inside the field Game.
    let mut running=0;let mut maxed=0;
    let mut game=FireRedGame::new("PalletTown").unwrap();
    for line in include_str!("../../../../../../assets/recreation-story-coverage/oracle/hof/attempt-003/clock-rev0.csv").lines().skip(1) {
        let r:Vec<u64>=line.split(',').map(|v|v.parse().unwrap()).collect();
        if r[1]!=1 && !(r[1]==2 && r[2]==999) {continue;}
        if r[6]==0 {game.play_frames=(r[2]*3600+r[3]*60+r[4])*60+r[5];}
        game.tick_play_time();
        assert_eq!(game.play_frames,(r[8]*3600+r[9]*60+r[10])*60+r[11],"C clockcase{} frame{}",r[0],r[6]);
        if r[1]==1 {running+=1;}else{maxed+=1;}
    }
    assert_eq!((running,maxed),(12,3));
}

#[test]
fn hof_original_failed_overlay_blocks_ceremony_callbacks_but_ticks_clock_once() {
    fn state(game:&FireRedGame)->serde_json::Value {
        game.hall_of_fame_screen.as_ref().unwrap().debug_state()
    }
    fn callback(game:&mut FireRedGame,key:Option<GbButton>) {
        let mut input=InputState::new();input.begin_frame();if let Some(key)=key {input.press(key);}
        let before=game.play_frames;game.update_game_callback(&input);
        assert_eq!(game.play_frames,before+1,"callback owner ticks running clock once, including failure");
    }
    let mut game=FireRedGame::new("PokemonLeague_HallOfFame").unwrap();
    game.party.push(Mon::new(&game.pokedex,"HORSEA",5,&["BUBBLE"]));
    game.game_stats.set("GAME_STAT_ENTERED_HOF",20);
    game.game_stats.set("GAME_STAT_SAVED_GAME",77);
    game.hof_test_save_outcomes.extend((0..4).map(|_|Err("independent controlled write failure".into())));
    game.enter_hall_of_fame();
    let tile=game.actor.tile();let mut ready=false;
    for _ in 0..256 {
        callback(&mut game,None);
        assert_eq!(game.actor.tile(),tile);
        if state(&game)["save_failed_state"].as_u64()==Some(6) {ready=true;break;}
    }
    assert!(ready,"initial save plus source three retries reaches A-acknowledgement state");
    assert_eq!(game.hof_test_saves.len(),4);
    assert_eq!(game.hall_of_fame.len(),1,"three retries never append three extra teams");
    assert_eq!(game.game_stats.get("GAME_STAT_ENTERED_HOF"),24);
    assert_eq!(game.game_stats.get("GAME_STAT_SAVED_GAME"),77);
    for (i,json) in game.hof_test_saves.iter().enumerate() {
        let saved=SaveState::from_json(json).unwrap();
        assert_eq!(saved.game_stats.iter().find(|(name,_)|name=="GAME_STAT_ENTERED_HOF").unwrap().1,21+i as u32);
        assert_eq!(saved.hall_of_fame.len(),1);
    }
    let frozen=state(&game);assert_eq!(frozen["counter"],32);
    assert_eq!(frozen["save_failed_recovered"],false);
    for _ in 0..4 {
        callback(&mut game,Some(GbButton::B));
        let current=state(&game);
        for key in ["phase","counter","mon_index","mon_count"] {assert_eq!(current[key],frozen[key]);}
        assert_eq!(current["save_failed_state"],6,"B cannot dismiss native save-failure A gate");
        assert_eq!(game.hof_test_saves.len(),4);
    }
    callback(&mut game,Some(GbButton::A));assert_eq!(state(&game)["save_failed_state"],7);
    callback(&mut game,None);assert_eq!(state(&game)["save_failed_state"],8);
    callback(&mut game,None);assert!(state(&game)["save_failed_state"].is_null());
    assert_eq!(state(&game)["counter"],32,"restore callback still suppresses ceremony task");
    callback(&mut game,None);assert_eq!(state(&game)["counter"],31);
}

#[test]
fn hof_original_registration_precedes_actual_save_by_one_callback() {
    // Complete source Task_Hof_InitTeamSaveData appends/showsSaving, then
    // schedules Task_Hof_TrySaveData for the following task callback.
    let mut game=FireRedGame::new("PokemonLeague_HallOfFame").unwrap();
    game.party.push(Mon::new(&game.pokedex,"HORSEA",5,&["BUBBLE"]));
    game.game_stats.set("GAME_STAT_ENTERED_HOF",0);
    game.game_stats.set("GAME_STAT_SAVED_GAME",77);
    game.enter_hall_of_fame();
    let mut prepared=false;
    for _ in 0..256 {
        game.update_game_callback(&InputState::new());
        let state=game.hall_of_fame_screen.as_ref().unwrap().debug_state();
        if state["phase"]=="TrySave" {prepared=true;break;}
    }
    assert!(prepared);
    assert_eq!(game.hall_of_fame.len(),1);
    assert_eq!(game.hall_of_fame_records.len(),1);
    assert!(game.hof_test_saves.is_empty(),"Saving message/register callback is before actual disk attempt");
    assert_eq!(game.game_stats.get("GAME_STAT_ENTERED_HOF"),0);
    game.update_game_callback(&InputState::new());
    assert_eq!(game.hof_test_saves.len(),1);
    assert_eq!(game.game_stats.get("GAME_STAT_ENTERED_HOF"),1);
    assert_eq!(game.game_stats.get("GAME_STAT_SAVED_GAME"),77);
    assert_eq!(game.hall_of_fame.len(),1);
}
