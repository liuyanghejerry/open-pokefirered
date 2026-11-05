use super::*;
use std::io::Read;

#[test]
fn game_stat_increment_all_ids_and_boundaries_match_original_c() {
    let mut raw = Vec::new();
    flate2::read::GzDecoder::new(&include_bytes!(
        "../../../../assets/battle_stats_native/increments.bin.gz")[..])
        .read_to_end(&mut raw).unwrap();
    assert_eq!(raw.len(), 2304 * 11);
    let provenance: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../assets/battle_stats_native/provenance.json")).unwrap();
    let names = provenance["names"].as_array().unwrap();
    assert_eq!(names.len(), firered_data::game_stats::names().len());
    for (id, name) in names.iter().enumerate() {
        assert_eq!(firered_data::game_stats::names()[id], name.as_str().unwrap());
    }
    for row in raw.chunks_exact(11) {
        let id = row[0] as usize;
        let before = u32::from_le_bytes(row[1..5].try_into().unwrap());
        let expected = u32::from_le_bytes(row[5..9].try_into().unwrap());
        let mut stats = firered_data::game_stats::GameStats::new();
        if id < names.len() {
            let name = names[id].as_str().unwrap();
            stats.set(name, before);
            stats.increment(name);
            assert_eq!(stats.get(name), expected, "C id {id}, before {before}");
            assert_eq!(&row[9..], &[1,1]);
            assert_eq!(firered_data::game_stats::GameStats::from_saved_pairs(&stats.saved_pairs()), stats);
        } else {
            stats.set("GAME_STAT_STEPS", before);
            let unchanged = stats.clone();
            stats.increment(&format!("UNUSED_GAME_STAT_{id}"));
            assert_eq!(stats, unchanged);
            assert_eq!(&row[9..], &[0,0]);
            assert_eq!(expected, before);
        }
    }
}

fn stat_command(g: &mut FireRedGame, command: &str, args: &[&str]) {
    let mut run = ScriptRun {ram: Default::default(), engine: ScriptEngine::Legacy,
        label: "stat-boundary".into(), owner: None, frames: Vec::new(),
        last_trainer: None, text_pointer: None, wait: ScriptWait::None, delay: 0};
    g.execute_script_statement(&mut run, command, args, None, &|_|false);
}

#[test]
fn accepted_battle_setup_counters_match_108_original_c_cases_before_transition() {
    let data: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../assets/battle_stats_native/starts.json")).unwrap();
    let names = data["names"].as_array().unwrap();
    let rows = data["cases"].as_array().unwrap();
    assert_eq!(rows.len(), 108);
    for row in rows {
        let kind = row["kind"].as_str().unwrap();
        let before = row["before"].as_u64().unwrap() as u32;
        let map = if kind == "ghost" {"PokemonTower_3F"} else {"Route2"};
        let mut g = FireRedGame::new(map).unwrap();
        g.teleport(3, 5);
        g.party = vec![Mon::new(&g.pokedex,"CHARMANDER",30,&["EMBER"]),
                       Mon::new(&g.pokedex,"RATTATA",30,&["TACKLE"])];
        for name in names { g.game_stats.set(name.as_str().unwrap(), before); }
        match kind {
            "wild" | "ghost" | "safari" => {
                g.safari_active = kind == "safari";
                for _ in 0..1000 {
                    g.roll_step_encounter(map, false, false);
                    if g.pending_encounter.is_some() {break;}
                }
                assert!(g.pending_encounter.is_some(), "accepted {kind} encounter");
            }
            "roamer" => {
                g.roamer = Some(firered_data::roamer::RoamerState {
                    species:"RAIKOU".into(),level:50,ivs:[0;6],hp:100,
                    personality:Some(123),status:None,active:true,location:map.into(),history:Default::default()});
                g.rng = EncounterRng::new(2);
                assert!(g.sweet_scent_encounter());
                assert!(g.pending_roamer);
            }
            "old_man" => stat_command(&mut g,"special",&["StartOldManTutorialBattle"]),
            "scripted" => {
                stat_command(&mut g,"setwildbattle",&["SPECIES_SNORLAX","30","ITEM_NONE"]);
                stat_command(&mut g,"dowildbattle",&[]);
            }
            "marowak_hidden" | "marowak_scope" => {
                if kind == "marowak_scope" {assert!(g.bag.add("SILPH_SCOPE",1));}
                stat_command(&mut g,"setwildbattle",&["SPECIES_MAROWAK","30","ITEM_NONE"]);
                stat_command(&mut g,"special",&["StartMarowakBattle"]);
            }
            "legendary" => {
                stat_command(&mut g,"setwildbattle",&["SPECIES_HO_OH","70","ITEM_NONE"]);
                stat_command(&mut g,"special",&["StartLegendaryBattle"]);
            }
            "trainer" => g.start_trainer_battle("LEADER_BROCK"),
            "tower_single" | "tower_double" => {
                let mode = if kind == "tower_double" {firered_data::trainer_tower::CHALLENGE_DOUBLE}
                    else {firered_data::trainer_tower::CHALLENGE_SINGLE};
                g.tower = Some(firered_data::trainer_tower::TowerChallenge::start(mode));
                g.start_tower_battle(0);
                assert!(g.battle.is_some() || g.double_battle.is_some());
            }
            _ => unreachable!(),
        }
        for (id, name) in names.iter().enumerate() {
            assert_eq!(g.game_stats.get(name.as_str().unwrap()), row["counts"][id].as_u64().unwrap() as u32,
                "original {kind} start, before {before}, stat {name}");
        }
        if before == 0 {
            let saved = g.game_stats.clone();
            for _ in 0..500 {g.update(&InputState::new());}
            assert_eq!(g.game_stats, saved, "{kind} transition/init cannot count again");
        }
    }
}

#[test]
fn rejected_encounters_and_invalid_trainers_do_not_count() {
    let mut g = FireRedGame::new("PalletTown").unwrap();
    let before = g.game_stats.clone();
    g.roll_step_encounter("PalletTown",false,false);
    assert!(!g.sweet_scent_encounter());
    g.start_trainer_battle("MISSING_TRAINER");
    assert_eq!(g.game_stats,before);
    g.party.clear();
    g.start_trainer_battle("LEADER_BROCK");
    assert_eq!(g.game_stats,before);
}
