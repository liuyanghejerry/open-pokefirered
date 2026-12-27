// Original behavior regressions: child of quest_log_game. Initial captured scenes are controlled
// fixtures; load_quest_log_scene is the actual production owner under test.
// No manual service ticks or state changes after entering that loader.
use super::*;
use firered_data::quest_log::{NativeScene,ObjectTemplate};

fn source_scene(map:&str,start_type:u8)->(FireRedGame,NativeScene) {
    let mut source=FireRedGame::new(map).unwrap();
    source.vars.set("VAR_RENEWABLE_ITEM_STEP_COUNTER",1500);
    let scene=source.capture_live_quest_log_scene_state(start_type)
        .expect("initial native physical object slots are capturable");
    (source,scene)
}
fn player(scene:NativeScene,start_type:u8)->FireRedGame {
    let mut g=FireRedGame::new("PalletTown").unwrap();
    g.quest_log.begin(scene);
    g.quest_log_playback=Some(Box::new(QuestLogPlayback::new([start_type,0,0,0]).unwrap()));
    // Independent inverse of original LCG: its first4 draws (the existing
    // QL_ResetPartyAndPC placeholder CreateMon) finish at0x12340007, which is
    // the starting state of original-C case eligible_map_7. This is a declared
    // service prefix, not a claim that the whole QL loader was compiled in C.
    g.rng=firered_data::EncounterRng::from_native_state(0x4b6a_35f3);
    g
}
fn native_flags(hex:&str)->Vec<u8> {
    hex.as_bytes().chunks_exact(2).map(|pair|u8::from_str_radix(
        std::str::from_utf8(pair).unwrap(),16).unwrap()).collect()
}

#[test]
fn renewable_quest_log_warp_load_samples_but_normal_load_preserves_counter() {
    let expected:serde_json::Value=include_str!("../../../../../../assets/recreation-navel-rock/drafts/renewable-hidden-next-001/original-c/attempt-002/expected.jsonl").lines()
        .map(|line|serde_json::from_str::<serde_json::Value>(line).unwrap())
        .find(|row|row["name"]=="eligible_map_7_OneIsland_TreasureBeach").unwrap();
    for start_type in [1,2] {
        let (_source,scene)=source_scene("OneIsland_TreasureBeach",start_type);
        let mut snapshot=scene.snapshot();snapshot.flags=[0xa5;288];
        let mut g=player(NativeScene::capture(&snapshot),start_type);
        g.load_quest_log_scene(0,start_type).unwrap();
        let (want_counter,want_draws,want_state,want_flags)=if start_type==2 {
            (0,19,expected["rng_state"].as_u64().unwrap() as u32,
             native_flags(expected["flags"].as_str().unwrap()))
        } else {(1500,4,0x1234_0007,vec![0xa5;288])};
        assert_eq!(g.vars.get("VAR_RENEWABLE_ITEM_STEP_COUNTER"),want_counter);
        assert_eq!((g.rng.calls(),g.rng.state()),(want_draws,want_state));
        let flags=g.flags.native_snapshot();
        for row in include_bytes!("../../../../../../assets/recreation-navel-rock/drafts/renewable-hidden-next-001/native-table.bin").chunks_exact(28) {
            for &id in &row[4..] {if id!=255 {
                let flag=1000+usize::from(id);let mask=1u8<<(flag%8);
                assert_eq!(flags[flag/8]&mask,want_flags[flag/8]&mask,"start{start_type}/flag{flag}");
            }}
        }
    }
}

#[test]
fn renewable_quest_log_warp_transition_precedes_snapshot_templates_and_layout() {
    let base=firered_data::map_layouts::id_of("LAYOUT_THREE_ISLAND_DUNSPARCE_TUNNEL").unwrap();
    let dug=firered_data::map_layouts::id_of("LAYOUT_THREE_ISLAND_DUNSPARCE_TUNNEL_DUG_OUT").unwrap();
    for national in [false,true] { for start_type in [1,2] {
        let (mut source,_)=source_scene("ThreeIsland_DunsparceTunnel",start_type);
        source.vars.set("VAR_NATIONAL_DEX",if national {0x6258}else{0});
        source.set_flag_value("FLAG_SYS_NATIONAL_DEX",national);
        source.national_dex_magic=if national {0xb9}else{0};
        source.clear_flag("FLAG_WORLD_MAP_THREE_ISLAND_DUNSPARCE_TUNNEL");
        source.vars.set("VAR_TEMP_1",9);
        let mut snapshot=source.capture_live_quest_log_scene_state(start_type).unwrap().snapshot();
        snapshot.vars[0x40ae-0x4000]=base; // VAR_QLBAK_MAP_LAYOUT (original vars.h)
        let old=snapshot.templates[0];
        snapshot.templates[0]=ObjectTemplate::capture(2,2,old.elevation(),old.movement_type());
        let mut g=player(NativeScene::capture(&snapshot),start_type);
        g.national_dex_magic=if national {0xb9}else{0};
        g.load_quest_log_scene(0,start_type).unwrap();
        assert_eq!(g.map.layout_id(),if start_type==2&&national {dug}else{base});
        assert_eq!(g.flags.get("FLAG_WORLD_MAP_THREE_ISLAND_DUNSPARCE_TUNNEL"),Some(start_type==2));
        assert_eq!(g.vars.get("VAR_TEMP_1"),if start_type==2 {0}else{9});
        assert_eq!(g.object_templates.slots()[0].position(),(2,2),
            "state1 snapshot restoration follows state0 OnTransition");
        assert_eq!(g.vars.get("VAR_RENEWABLE_ITEM_STEP_COUNTER"),1500,
            "Dunsparce is not in the native renewable-map table");
    }}
}
