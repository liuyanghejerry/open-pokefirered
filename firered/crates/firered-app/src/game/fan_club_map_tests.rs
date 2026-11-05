use super::*;
use std::io::Read;

const MAP: &str = "SaffronCity_PokemonTrainerFanClub";
const SCENE: &str = "VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB";
const TIMER: &str = firered_data::fan_club::LOSE_FAN_TIMER_VAR;

fn cases() -> Vec<u8> {
    let mut raw = Vec::new();
    flate2::read::GzDecoder::new(&include_bytes!(
        "../../../../assets/fan_club_decay_native/cases.bin.gz")[..])
        .read_to_end(&mut raw).unwrap();
    assert_eq!(raw.len(), 114_688 * 22);
    raw
}

fn u16_at(row: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes(row[offset..offset+2].try_into().unwrap())
}

fn u32_at(row: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(row[offset..offset+4].try_into().unwrap())
}

#[test]
fn fan_club_decay_kernel_matches_original_c_masks_hours_timer_and_rng_calls() {
    for (index, row) in cases().chunks_exact(22).enumerate() {
        let mut counter = u16_at(row, 0);
        let mut rng = EncounterRng::from_native_state(u32_at(row, 6));
        let timer = firered_data::fan_club::try_lose_from_play_time(
            &mut counter, u16_at(row, 2), u16_at(row, 4), &mut rng);
        assert_eq!((counter, timer, rng.state(), rng.calls()),
                   (u16_at(row, 10), u16_at(row, 12), u32_at(row, 14), u64::from(u32_at(row, 18))),
                   "original C case {index}");
    }
}

#[test]
fn fan_club_decay_special_matches_original_c_and_preserves_unrelated_state() {
    let mut g = FireRedGame::new("PalletTown").unwrap();
    let party = serde_json::to_value(&g.party).unwrap();
    let bag = g.bag.clone();
    g.vars.set("VAR_RESULT", 0x4567);
    g.vars.set("VAR_0x8004", 0x1234);
    for (index, row) in cases().chunks_exact(22).enumerate() {
        g.set_fan_counter(u16_at(row, 0));
        g.play_frames = u64::from(u16_at(row, 2)) * 60 * 3600;
        g.vars.set(TIMER, u16_at(row, 4));
        g.rng = EncounterRng::from_native_state(u32_at(row, 6));
        assert_eq!(g.value_special("Script_TryLoseFansFromPlayTime"), Some(0));
        assert_eq!((g.fan_counter(), g.vars.get(TIMER), g.rng.state(), g.rng.calls()),
                   (u16_at(row, 10), u16_at(row, 12), u32_at(row, 14), u64::from(u32_at(row, 18))),
                   "original C special case {index}");
        assert_eq!(g.vars.get("VAR_RESULT"), 0x4567);
        assert_eq!(g.vars.get("VAR_0x8004"), 0x1234);
    }
    assert_eq!(serde_json::to_value(&g.party).unwrap(), party);
    assert_eq!(g.bag, bag);
}

#[test]
fn fan_club_transition_does_not_decay_before_first_meeting() {
    for scene in [0, 1] {
        let mut g = FireRedGame::new("PalletTown").unwrap();
        g.vars.set(SCENE, scene);
        g.set_fan_counter(0x0780); // initial three fans from Hall of Fame
        g.vars.set(TIMER, 0);
        g.play_frames = 25 * 60 * 3600;
        let counter = g.fan_counter();
        g.enter_map(MAP, 5, 15);
        assert_eq!(g.vars.get(TIMER), 0, "scene {scene} must not call decay");
        assert_eq!(g.fan_counter(), counter);
        assert!(g.cutscene.is_none(), "the original OnFrame owns the meeting");
    }
}

#[test]
fn fan_club_transition_seats_newly_lost_fans_before_object_spawn() {
    let mut g = FireRedGame::new("PalletTown").unwrap();
    g.fan_club_game_clear();
    g.vars.set(SCENE, 2);
    g.set_fan_counter(0xff80);
    g.vars.set(TIMER, 0);
    g.play_frames = 12 * 60 * 3600;
    g.rng = EncounterRng::from_native_state(1);
    let row = cases().chunks_exact(22).find(|r| u16_at(r,0)==0xff80
        && u16_at(r,2)==12 && u16_at(r,4)==0 && u32_at(r,6)==1).unwrap().to_vec();
    let party = serde_json::to_value(&g.party).unwrap();
    let bag = g.bag.clone();
    assert!(FireRedGame::map_script_wired(MAP, "on_transition"));
    assert!(firered_data::object_scripts::is_map_script_runnable(MAP, "on_transition"));
    g.enter_map(MAP, 5, 15);
    assert_eq!(g.fan_counter(), u16_at(&row, 10));
    assert_eq!(g.vars.get(TIMER), u16_at(&row, 12));
    // Original map.json near-table poses; far poses come from scripts.inc.
    let near = [((7,13), Direction::Left), ((3,13), Direction::Right),
        ((3,12), Direction::Right), ((6,11), Direction::Down),
        ((7,12), Direction::Left), ((9,11), Direction::Down),
        ((9,12), Direction::Up), ((5,11), Direction::Down)];
    let far = [((5,2), Direction::Up), ((7,4), Direction::Left),
        ((2,2), Direction::Up), ((3,4), Direction::Right),
        ((4,6), Direction::Up), ((10,3), Direction::Up),
        ((7,5), Direction::Left), ((9,6), Direction::Left)];
    for member in 0..8 {
        let n = g.npcs.iter().find(|n| n.script == firered_data::fan_club::MEMBERS[member].script).unwrap();
        let expected = if firered_data::fan_club::is_fan(u16_at(&row,10),member) {near[member]} else {far[member]};
        assert_eq!((n.tile(), n.facing), expected, "member {}", member+1);
    }
    assert_eq!(g.vars.get("VAR_0x8004"), 7);
    assert_eq!(g.vars.get("VAR_RESULT"), u16::from(firered_data::fan_club::is_fan(g.fan_counter(),7)));
    assert_eq!(serde_json::to_value(&g.party).unwrap(), party);
    assert_eq!(g.bag, bag);
}

#[test]
fn fan_club_first_meeting_runs_original_on_frame_and_returns_controls_once() {
    let mut g = FireRedGame::new("PalletTown").unwrap();
    g.fan_club_game_clear();
    g.enter_map(MAP, 5, 15);
    assert!(g.cutscene.is_none());
    assert!(FireRedGame::map_script_wired(MAP, "on_frame"));
    let mut input = InputState::new();
    let mut imported = false;
    let mut sources = std::collections::BTreeSet::new();
    for frame in 0..8000 {
        input.begin_frame();
        if frame % 8 == 0 { input.press(GbButton::A); } else { input.release(GbButton::A); }
        // Use the public callback: it captures pad edges for the field
        // printer and performs the actual sprite/window presentation tail.
        g.update(&input);
        imported |= g.script_run.as_ref().is_some_and(|run|
            run.label == "SaffronCity_PokemonTrainerFanClub_OnFrame");
        if let Some(source) = g.native_field_message.debug()["source"].as_str() {
            sources.insert(source.to_string());
        }
        assert!(g.cutscene.is_none(), "must not fall back to the handwritten dialogue queue");
        if g.fan_club_scene() == 2 && !g.field_controls_locked() { break; }
    }
    assert!(imported, "actual imported OnFrame closure must own the interaction");
    for text in ["SaffronCity_PokemonTrainerFanClub_Text_HuhYou",
                 "SaffronCity_PokemonTrainerFanClub_Text_YourePlayerWereYourFansNow"] {
        assert!(sources.contains(text), "original field printer must render {text}; got {sources:?}");
    }
    assert_eq!(g.fan_club_scene(), 2, "frames={:?} wait={:?} printer={}",
        g.script_run.as_ref().map(|run|&run.frames),
        g.script_run.as_ref().map(|run|&run.wait), g.native_field_message.debug());
    assert!(!g.field_controls_locked());
    let girl = g.npcs.iter().find(|n| n.script.ends_with("_CrushGirl")).unwrap();
    assert_eq!(girl.tile(), (6,15));
    assert_eq!(g.fan_counter(), 0x0780);
    assert!(g.pending_on_frame_map_script().is_none(), "completed meeting cannot replay");
}

#[test]
fn fan_club_continue_does_not_replay_transition_or_decay_again() {
    let mut g = FireRedGame::new("PalletTown").unwrap();
    g.fan_club_game_clear();
    g.vars.set(SCENE, 2);
    g.set_fan_counter(0xff80);
    g.vars.set(TIMER, 0);
    g.play_frames = 12 * 60 * 3600;
    g.enter_map(MAP, 5, 15);
    // Time passes while inside the room; loading that save is not a visit.
    g.play_frames = 25 * 60 * 3600;
    let mut save = g.to_save();
    let counter = g.fan_counter();
    let timer = g.vars.get(TIMER);
    for legacy in [false, true] {
        if legacy { save.field_objects = None; }
        let mut restored = FireRedGame::new("PalletTown").unwrap();
        restored.load_save(&save);
        assert_eq!((restored.fan_counter(), restored.vars.get(TIMER)), (counter, timer));
        assert!(restored.cutscene.is_none());
        assert!(restored.pending_on_frame_map_script().is_none());
    }
}
