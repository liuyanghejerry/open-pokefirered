use super::*;

#[test]
fn ship_tasks_and_sprite_callbacks_match_original_c_frames() {
    let cases: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../assets/ss_anne_native/original/cases.json")).unwrap();
    let mut frames = 0;
    for case in cases.as_array().unwrap() {
        let mut g = FireRedGame::new("SSAnne_Exterior").unwrap();
        let i = g.npcs.iter().position(|n| n.sprite_name == "ss_anne").unwrap();
        let boat_x = case["boat_x"].as_i64().unwrap() as i16;
        g.camera.position.x = g.npcs[i].px + 8.0 - f32::from(boat_x);
        // Controlled occupied host slots, matching the C fixture's service
        // boundary. A full pool after wake creation exercises smoke failure.
        g.field_sprite_slots = [None; 64];
        let occupied = case["occupied"].as_u64().unwrap() as usize;
        g.field_sprite_slots[..occupied].fill(Some(FieldSpriteOwner::CameraHelper));
        let world = (g.npcs[i].px, g.npcs[i].py, g.npcs[i].tile());
        g.start_ss_anne_departure(ScriptEngine::Legacy);
        let id = g.native_field_tasks.pool.slots.iter().position(|t|t.active && t.function==Function::SsAnneInit).unwrap();
        assert_eq!(g.native_field_tasks.pool.slots[id].priority,8);
        for row in case["frames"].as_array().unwrap() {
            let f = row[0].as_u64().unwrap();
            g.tick_native_field_tasks();
            for id in 0..64 {
                if g.field_sprite_slots[id] == Some(FieldSpriteOwner::SsAnne) {
                    g.tick_ss_anne_sprite(id as u8);
                }
            }
            let task = &g.native_field_tasks.pool.slots[id];
            let phase = if !task.active {3} else {match task.function {
                Function::SsAnneInit=>0,Function::SsAnneRun=>1,Function::SsAnneFinish=>2,_=>panic!("lost ship task"),
            }};
            assert_eq!(phase, row[1], "phase, boat={boat_x}, occupied={occupied}, frame={f}");
            for (slot,column) in [(0,2),(1,3),(2,4),(3,5)] {
                assert_eq!(task.data[slot],row[column],"task data[{slot}], frame={f}");
            }
            assert_eq!(g.sfx.recent().iter().filter(|s|s.name=="SE_SS_ANNE_HORN").count(),row[7]);
            assert_eq!(g.npcs[i].sprite_x2, row[6]);
            let mut actual = g.ss_anne_sprites.iter().map(|s|s.debug()).collect::<Vec<_>>();
            actual.sort_by_key(|s|s[0].as_u64());
            assert_eq!(serde_json::json!(actual), row[11], "sprites, boat={boat_x}, occupied={occupied}, frame={f}");
            assert_eq!((g.npcs[i].px, g.npcs[i].py, g.npcs[i].tile()), world);
            frames += 1;
        }
        assert!(g.ss_anne.task(&g.native_field_tasks).is_none());
        assert!(g.ss_anne_sprites.is_empty());
        assert!(!g.field_sprite_slots.contains(&Some(FieldSpriteOwner::SsAnne)));
    }
    assert_eq!(frames, 8412);
}

#[test]
fn ship_effects_use_native_centres_and_join_oam_priority_order() {
    let mut g = FireRedGame::new("SSAnne_Exterior").unwrap();
    g.ss_anne_sprites = vec![
        DepartureSprite {sprite_id:3,kind:Kind::Wake,x:120,age:13},
        DepartureSprite {sprite_id:4,kind:Kind::Smoke,x:120,age:11},
    ];
    let wake = &g.ss_anne_sprites[0];
    let smoke = &g.ss_anne_sprites[1];
    assert_eq!(wake.bounds(), (114,93,16,32));
    assert_eq!(smoke.bounds(), (114,70,16,16));
    let order = g.field_sprite_order(0);
    let smoke_rank = order.iter().position(|s|*s==FieldSprite::SsAnne(1)).unwrap();
    let wake_rank = order.iter().position(|s|*s==FieldSprite::SsAnne(0)).unwrap();
    assert!(smoke_rank < wake_rank);
    // OAM ordering above is independent of the framebuffer compositor.
}

#[test]
fn ship_render_matches_original_pngs_at_c_callback_positions() {
    let mut g=FireRedGame::new("SSAnne_Exterior").unwrap();
    let i=g.npcs.iter().position(|n|n.sprite_name=="ss_anne").unwrap();
    g.camera.position.x=g.npcs[i].px+8.0-88.0;
    g.field_sprite_slots=[None;64];
    g.field_sprite_slots[..3].fill(Some(FieldSpriteOwner::CameraHelper));
    g.start_ss_anne_departure(ScriptEngine::Legacy);
    let fixtures:[(usize,&[u8]);3]=[
        (130,include_bytes!("../../../../../assets/ss_anne_native/original/effects-frame-130.rgba")),
        (170,include_bytes!("../../../../../assets/ss_anne_native/original/effects-frame-170.rgba")),
        (201,include_bytes!("../../../../../assets/ss_anne_native/original/effects-frame-201.rgba")),
    ];
    for frame in 1..=201 {
        g.tick_native_field_tasks();
        for id in 0..64 {if g.field_sprite_slots[id]==Some(FieldSpriteOwner::SsAnne){g.tick_ss_anne_sprite(id as u8);}}
        if let Some((_,expected))=fixtures.iter().find(|(f,_)|*f==frame) {
            let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::new(0,0,0,0));
            for sprite in g.field_sprite_order(0).into_iter().rev() {
                if let FieldSprite::SsAnne(i)=sprite {g.draw_ss_anne_sprite(&mut fb,i);}
            }
            assert_eq!(fb.data.as_slice(),*expected,"original PNG/C effect layer at frame {frame}");
        }
    }
}
