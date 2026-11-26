// Revision002: compare native elevation fields separately from the existing
// legacy GroundState behavior initialization; draw still compares full loaded state.
// Real JSON -> Continue -> physical UP. The principal regression directly
// deserializes the frozen Native001 input; no game_on/teleport Navel entry.
// Synthetic bridge/cache variants are initial private fixtures, not ROM-map claims.
use super::*;
use firered_data::field_objects::{AuxiliaryObjectSnapshot as Aux, FieldElevationSnapshot as Elevation};

fn raw_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"),
        "/../../../assets/recreation-navel-rock/native-author-001/fixture-caught.json"))).unwrap()
}
fn restore(raw: serde_json::Value) -> FireRedGame {
    let snapshot = SaveState::from_json(&raw.to_string()).unwrap();
    let mut actual = FireRedGame::new("PalletTown").unwrap();
    actual.load_save(&snapshot);
    actual
}
fn auxiliary(cache: Option<Elevation>) -> serde_json::Value {
    serde_json::to_value(Aux { player_elevation: cache, ..Default::default() }).unwrap()
}
fn up_until_arrival(g: &mut FireRedGame) {
    let mut input = InputState::new();
    for _ in 0..96 {
        input.begin_frame(); input.press(GbButton::Up); g.update(&input);
        if g.actor.tile() == (9,12) && !g.actor.is_moving() { return; }
    }
    panic!("actual Continue input did not reach coordinate: {}", g.debug_server_state());
}
fn hooh_queued(g: &FireRedGame) -> bool {
    g.script_run.as_ref().is_some_and(|r|r.label=="NavelRock_Summit_EventScript_HoOh")
}

#[test]
fn continue_elevation_original_frozen_native_fixture_reaches_hooh_coord() {
    let raw = raw_fixture();
    assert!(raw["auxiliary_objects"].is_null());
    let mut g = restore(raw);
    assert_eq!((g.map.name(),g.actor.tile()),("NavelRock_Summit",(9,13)));
    assert_eq!(g.map.block_at(9,13), 0x3306, "original Summit metatile/collision/elevation");
    assert_eq!(g.map.block_at(9,12), 0x3306);
    let e = g.player_elevation.as_ref().expect("legacy load rebuilds a player ObjectEvent cache");
    assert_eq!((e.current,e.previous,e.previous_coords,e.fixed_priority),(3,3,(9,13),false));
    up_until_arrival(&mut g);
    assert!(hooh_queued(&g), "same native coordinate, not a manual interaction fallback");
}

#[test]
fn continue_elevation_original_missing_null_and_invalid_cache_are_initialized() {
    for variant in 0..4 {
        let mut raw = raw_fixture();
        match variant {
            0 => { raw.as_object_mut().unwrap().remove("auxiliary_objects"); },
            1 => raw["auxiliary_objects"] = serde_json::Value::Null,
            2 => raw["auxiliary_objects"] = auxiliary(None),
            _ => raw["auxiliary_objects"] = auxiliary(Some(Elevation {
                current:16, previous:3, previous_coords:(9,13), fixed_priority:true, behaviors:None,
            })),
        }
        let mut g = restore(raw);
        let e = g.player_elevation.as_ref().unwrap();
        assert_eq!((e.current,e.previous,e.previous_coords,e.fixed_priority),(3,3,(9,13),false),"variant{variant}");
        up_until_arrival(&mut g); assert!(hooh_queued(&g),"variant{variant}");
    }
}

#[test]
fn continue_elevation_original_valid_fixed_cache_is_not_recomputed() {
    let cache = Elevation {current:4,previous:7,previous_coords:(9,13),fixed_priority:true,behaviors:None};
    let mut raw = raw_fixture();raw["auxiliary_objects"]=auxiliary(Some(cache.clone()));
    let mut g = restore(raw);
    let loaded = g.player_elevation.as_ref().unwrap().clone();
    assert_eq!((loaded.current,loaded.previous,loaded.previous_coords,loaded.fixed_priority),
        (cache.current,cache.previous,cache.previous_coords,cache.fixed_priority),
        "ResumeMap preserves valid native elevation/coords/fixed priority");
    // Missing legacy GroundState starts at zero and is mirrored separately.
    // Original ClearObjectEvent zeroes behavior; 0x306 NavelRock attribute
    // index134 is 00000000, also the later native sampled behavior0.
    assert_eq!(loaded.behaviors,Some(firered_data::field_objects::FieldBehaviorSnapshot{current:0,previous:0}));
    let mut fb = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
    g.draw(&mut fb);g.draw(&mut fb);assert_eq!(g.player_elevation.as_ref().unwrap(),&loaded);
    let mut input=InputState::new();input.begin_frame();input.press(GbButton::Up);g.update(&input);
    let e=g.player_elevation.as_ref().unwrap();
    assert_eq!((e.current,e.previous,e.fixed_priority),(4,7,true),"native FixedPriority blocks ground elevation writes");
    assert_eq!(e.behaviors,Some(firered_data::field_objects::FieldBehaviorSnapshot{current:0,previous:0}),
        "native behavior sampling remains independent of FixedPriority");
    assert!(g.script_run.is_none());
}

#[test]
fn continue_elevation_original_coord_uses_previous_across_zero_and_fifteen() {
    // Original PlayerGetElevation returns previous. Original ground update:
    // current tile0 preserves previous; either sampled tile15 preserves both.
    for (tile,current,previous,should_run) in [(0u8,0u8,3u8,true),(15,4,3,true),(15,3,4,false)] {
        let mut g = restore({let mut raw=raw_fixture();raw["auxiliary_objects"]=auxiliary(Some(
            Elevation{current,previous,previous_coords:(9,13),fixed_priority:false,behaviors:None}));raw});
        // Precondition before the first actual update; the original event at
        //9,12 is unchanged (elevation3). Only two private grid heights vary.
        for y in [13,12] {let block=g.map.block_at(9,y);g.map.set_block(9,y,(block&0x0fff)|(u16::from(tile)<<12));}
        up_until_arrival(&mut g);
        assert_eq!(hooh_queued(&g),should_run,"tile{tile} current{current} previous{previous}");
        let e=g.player_elevation.as_ref().unwrap();assert_eq!((e.current,e.previous),(current,previous));
    }
}

#[test]
fn continue_elevation_original_coord_event_zero_is_the_only_wildcard() {
    let mut raw=raw_fixture();raw["auxiliary_objects"]=auxiliary(Some(Elevation{
        current:4,previous:7,previous_coords:(9,13),fixed_priority:false,behaviors:None}));
    let mut g=restore(raw);
    for y in [13,12] {let block=g.map.block_at(9,y);g.map.set_block(9,y,(block&0x0fff)|0xf000);}
    let event=g.events.coord_events.iter_mut().find(|c|c.x==9&&c.y==12).unwrap();
    assert_eq!(event.elevation,3);event.elevation=0; // initial controlled wildcard event
    up_until_arrival(&mut g);assert!(hooh_queued(&g));
    assert_eq!(g.player_elevation.as_ref().unwrap().previous,7);
}

#[test]
fn continue_elevation_original_questlog_coord_uses_the_same_previous_gate() {
    // Controlled recorded FieldInput leaf (no walking/VM clock claim); the
    // actual physical-UP cases above independently exercise the ordinary path.
    for (current,previous,wildcard,expected) in [(4,3,false,true),(3,4,false,false),(4,7,true,true)] {
        let mut raw=raw_fixture();raw["y"]=serde_json::json!(12);
        raw["auxiliary_objects"]=auxiliary(Some(Elevation{current,previous,previous_coords:(9,12),fixed_priority:true,behaviors:None}));
        let mut g=restore(raw);
        if wildcard {g.events.coord_events.iter_mut().find(|c|c.x==9&&c.y==12).unwrap().elevation=0;}
        assert_eq!(g.process_quest_log_field_input([0x40,0,2,0]),expected);
        assert_eq!(hooh_queued(&g),expected);
    }
}
