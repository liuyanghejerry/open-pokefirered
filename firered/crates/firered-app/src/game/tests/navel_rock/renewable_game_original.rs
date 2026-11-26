// Original behavior regressions: child of game::tests. Controlled loader-entry tests and one real
// keyboard step. These do not claim a qualified native/Web SAVE course.
use super::*;

fn expected(name:&str)->serde_json::Value {
    include_str!("../../../../../../../assets/recreation-navel-rock/drafts/renewable-hidden-next-001/original-c/attempt-002/expected.jsonl").lines()
        .map(|line|serde_json::from_str::<serde_json::Value>(line).unwrap())
        .find(|value|value["name"]==name).unwrap()
}
fn bytes(hex:&str)->Vec<u8> {
    hex.as_bytes().chunks_exact(2).map(|pair|
        u8::from_str_radix(std::str::from_utf8(pair).unwrap(),16).unwrap()).collect()
}
fn assert_renewable_bits(g:&FireRedGame,expected:&[u8]) {
    let actual=g.flags.native_snapshot();
    // Original C/ROM table bytes select the relevant native bits, not product
    // flags reconstructed from its table or current map's bg-event list.
    for row in include_bytes!("../../../../../../../assets/recreation-navel-rock/drafts/renewable-hidden-next-001/native-table.bin").chunks_exact(28) {
        for &id in &row[4..] {if id!=255 {
            let flag=1000+usize::from(id);let mask=1u8<<(flag%8);
            assert_eq!(actual[flag/8]&mask,expected[flag/8]&mask,"native flag{flag}");
        }}
    }
}

#[test]
fn renewable_game_new_game_sets_all_native_spots() {
    let g=FireRedGame::new("PalletTown").unwrap();
    let expected=expected("new_game_all_empty");
    assert_renewable_bits(&g,&bytes(expected["flags"].as_str().unwrap()));
    assert_eq!(g.vars.get("VAR_RENEWABLE_ITEM_STEP_COUNTER"),0);
}

#[test]
fn renewable_game_real_step_caps_saved_counter_without_sampling() {
    let mut g=game_on("PalletTown_PlayersHouse_2F",5,5);
    g.actor.set_facing(Direction::Down);
    g.vars.set("VAR_RENEWABLE_ITEM_STEP_COUNTER",1499);
    g.total_steps=1499;
    let flags=g.flags.native_snapshot();
    step(&mut g,GbButton::Down,STEP);
    assert_eq!(g.actor.tile(),(5,6));
    assert_eq!(g.total_steps,1500);
    assert_eq!(g.vars.get("VAR_RENEWABLE_ITEM_STEP_COUNTER"),1500);
    assert_renewable_bits(&g,&flags);
}

#[test]
fn renewable_game_warp_and_camera_load_all_rows_but_continue_does_not() {
    let expected=expected("eligible_map_7_OneIsland_TreasureBeach");
    let native_flags=bytes(expected["flags"].as_str().unwrap());
    for connection in [false,true] {
        let mut g=game_on("PalletTown",8,12);
        g.flags.restore_native_snapshot(&[0xa5;288]);g.story_flags.clear();
        g.roamer=None;g.roamer_via_connection=connection;
        g.vars.set("VAR_RENEWABLE_ITEM_STEP_COUNTER",1500);
        g.rng=firered_data::EncounterRng::from_native_state(0x1234_0007);
        g.enter_map("OneIsland_TreasureBeach",10,5);
        assert_eq!(g.vars.get("VAR_RENEWABLE_ITEM_STEP_COUNTER"),0);
        assert_renewable_bits(&g,&native_flags);
        assert_eq!(g.rng.calls(),15,"one draw per original row for either loader");
        assert_eq!(u64::from(g.rng.state()),expected["rng_state"].as_u64().unwrap());
        // Continue has its own ResumeMap path. Loading a valid saved counter
        // on an eligible map must not silently sample it a second time.
        g.vars.set("VAR_RENEWABLE_ITEM_STEP_COUNTER",1500);
        let saved=SaveState::from_json(&g.to_save().to_json()).unwrap();
        let before=g.flags.native_snapshot();
        let mut loaded=FireRedGame::new("PalletTown").unwrap();
        loaded.load_save(&saved);
        assert_eq!(loaded.map.name(),"OneIsland_TreasureBeach");
        assert_eq!(loaded.vars.get("VAR_RENEWABLE_ITEM_STEP_COUNTER"),1500);
        assert_renewable_bits(&loaded,&before);
    }
}
