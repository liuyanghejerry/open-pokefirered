use super::*;

#[cfg(test)]
mod substitute_swap_tests {
    use super::*;
    #[test]
    fn substitute_swap_matches_native_unsigned_boundary_reload_and_return_for_four_roles() {
        for id in 0..4 {for load_mon in [true,false] {
            let label=if load_mon {"Special_SubstituteToMon"} else {"Special_MonToSubstitute"};
            let mut anim=MoveAnim::from_label(MoveAnimsDb::shared(),label,id%2==0,id%2==0,0).unwrap();
            anim.bind_double_participants(id,id,std::array::from_fn(|_|"PORYGON".into()));
            anim.bind_substitute_pictures([load_mon;4]);
            let x=[32,200,90,152][id];let sign=if id%2==0 {-1} else {1};
            let mut native_x2=0;let mut state=0;let mut native_picture=load_mon;let mut callbacks=0;
            for _ in 0..200 {
                if anim.is_done() {break;}
                let task=anim.visual_tasks.iter().any(|t|matches!(t.machine,TaskMachine::SubstituteSwap {..}));
                if task {
                    callbacks+=1;
                    match state {
                        0=>{native_x2+=5*sign;if (x+native_x2+32) as u32>304 {state=1;}}
                        1=>{native_picture=!load_mon;state=2;}
                        _=>{native_x2-=5*sign;if native_x2*sign<=0 {native_x2=0;state=3;}}
                    }
                }
                anim.tick();
                assert_eq!(anim.battlers[id].x2,native_x2);
                assert_eq!(anim.substitute_picture[id],Some(native_picture));
                assert_eq!(anim.rng_calls,0);
                for partner in 0..4 {if partner!=id {assert_eq!(anim.battlers[partner].x2,0);}}
            }
            assert!(anim.is_done());assert_eq!(state,3);
            assert_eq!(callbacks,if id==0 {27} else if id==1 {31} else {51});
            assert_eq!(anim.drawn_substitute_picture(id),Some(!load_mon));
            assert!(anim.spawn_log.iter().all(|r|!r.default_lifetime));
        }}
    }
}

#[cfg(test)]
mod substitute_fade_tests {
    use super::*;
    #[test]
    fn substitute_fade_uses_three_callback_steps_and_reload_restores_only_its_picture() {
        for id in 0..4 {
            let mut a=MoveAnim::from_label(MoveAnimsDb::shared(),"General_SubstituteFade",id&1==0,id&1==0,0).unwrap();
            a.bind_double_participants(id,id,std::array::from_fn(|_|"PORYGON".into()));a.bind_substitute_pictures([true;4]);
            let mut callbacks:u32=0;let mut partial=false;let mut cleared=false;let mut body=false;
            for _ in 0..500 {
                if a.is_done() {break;}
                if a.visual_tasks.iter().any(|t|matches!(t.machine,TaskMachine::SubstituteFade {..})) {callbacks+=1;}
                let expected=if callbacks==0 {16} else {16-((callbacks.saturating_sub(1)/3).min(16)) as u8};
                a.tick();
                if callbacks>0 && callbacks<50 && a.visual_tasks.iter().any(|t|matches!(t.machine,TaskMachine::SubstituteFade {..})) {assert_eq!(a.picture_alpha[id],expected);}
                partial|=a.drawn_picture_alpha(id)>0 && a.drawn_picture_alpha(id)<16;cleared|=a.drawn_picture_alpha(id)==0;
                body|=a.drawn_substitute_picture(id)==Some(false);assert_eq!(a.rng_calls,0);
                for partner in 0..4 {if partner!=id {assert_eq!(a.drawn_picture_alpha(partner),16);assert_eq!(a.drawn_substitute_picture(partner),Some(true));}}
            }
            assert!(a.is_done() && partial && cleared && body);assert_eq!(callbacks,50);assert_eq!(a.drawn_picture_alpha(id),16);
            assert!(a.spawn_log.iter().filter(|s|s.name=="AnimTask_SubstituteFadeToInvisible").all(|s|!s.default_lifetime));
        }
    }
}

#[cfg(test)]
mod substitute_creation_original_tests {
    use super::*;
    #[test]
    fn substitute_creation_matches_original_c_affine_drop_bounce_picture_and_sounds() {
        let rows:Vec<Vec<i32>>=include_str!("../../../tests/fixtures/single_substitute_create_original.csv").lines().skip(1).map(|line|line.split(',').map(|v|v.parse().unwrap()).collect()).collect();
        for player in [true,false] {
            let id=usize::from(!player);let mut a=MoveAnim::new(MoveAnimsDb::shared(),"SUBSTITUTE",player,!player,0).unwrap();a.species=["PORYGON".into(),"PORYGON".into()];a.bind_substitute_pictures([false;4]);
            // The initializer runs in CB1, the first scale change in the
            // same frame's CB2. The screen reads pre-task OAM one frame later.
            let mut rng = firered_data::EncounterRng::from_native_state(41);
            assert!(a.native_main_callback_shared(&mut rng));
            let initial_sounds = a.sfx_log.len();
            let samples: Vec<_> = rows.iter().filter(|r| r[0] == id as i32).collect();
            let callbacks = samples.len();
            let matrix = |r: &Vec<i32>| (r[6] != 256 || r[7] != 256).then_some((r[6], 0, 0, r[7]));
            for (index, &r) in samples.iter().enumerate() {
                assert!(a.visual_tasks.iter().any(|t| matches!(t.machine, TaskMachine::MonToSubstitute { .. })));
                if index > 1 { assert!(a.native_main_callback_shared(&mut rng)); }
                if index > 0 { assert!(a.native_main_cb2_shared(&mut rng)); }
                assert_eq!((a.battlers[id].x2, a.battlers[id].y2), (r[2], r[3]));
                assert_eq!(a.substitute_picture[id], Some(r[4] != 0));
                assert_eq!(a.picture_alpha[id] == 0, r[5] != 0);
                assert_eq!(a.picture_matrix[id], matrix(r));
                let shown = samples[index.saturating_sub(2)];
                assert_eq!(a.drawn_battler_offset(id), (shown[2], shown[3]));
                assert_eq!(a.drawn_substitute_picture(id), Some(shown[4] != 0));
                assert_eq!(a.drawn_picture_alpha(id), if shown[5] != 0 { 0 } else { 16 });
                assert_eq!(a.drawn_picture_matrix(id), matrix(shown));
                assert_eq!(a.sfx_log.len() - initial_sounds, r[8] as usize);
                assert_eq!(a.rng_calls, 0);
            }
            assert!(callbacks>50);for _ in 0..20 {if a.is_done(){break;}a.tick();}assert!(a.is_done());assert_eq!(a.sfx_log.iter().filter(|s|s.song==118).count(),2);
            assert!(a.spawn_log.iter().filter(|s|s.name=="AnimTask_MonToSubstitute").all(|s|!s.default_lifetime));
        }
    }
}

#[cfg(test)]
mod wrap_selector_original_tests {
    use super::*;
    #[test]
    fn trap_selector_matches_all_original_u16_rows_and_destroys_in_same_vm_callback() {
        let rows=include_str!("../../../tests/fixtures/wrap_selector_original.csv");
        for line in rows.lines() {let v:Vec<i32>=line.split(',').map(|s|s.parse().unwrap()).collect();assert_eq!(trapped_move_animation_id(v[0] as u16),v[1]);assert_eq!(v[2],1);}
        let d:MoveAnimsDb=serde_json::from_str(r#"{"moves":{"TEST":{"id":1,"entry":"E"}},"labels":{"E":[["createvisualtask","AnimTask_GetTrappedMoveAnimId",5],["waitforvisualfinish"],["end"]]}}"#).unwrap();
        for id in [20,35,83,128,250,328,0,65535] {
            let mut a=MoveAnim::new(&d,"TEST",true,true,0).unwrap();a.bind_battle_animation_arg(id);a.tick();
            assert!(a.is_done());assert!(a.visual_tasks.is_empty());assert_eq!(a.args[0],trapped_move_animation_id(id));assert_eq!(a.rng_calls,0);
        }
    }
}

#[cfg(test)]
mod constrict_binding_tests {
    use super::*;
    #[test]
    fn binding_holds_affine_until_signal_then_squeezes_exactly_requested_cycles() {
        let gfx=firered_data::move_anim_gfx::MoveAnimGfx::shared();let template=gfx.template("gConstrictBindingSpriteTemplate").unwrap();
        for variant in [0,1] {for repeats in [1,2,3] {
            let text=format!(r#"{{"moves":{{"TEST":{{"id":1,"entry":"E"}}}},"labels":{{"E":[["loadspritegfx",10000],["createsprite","gConstrictBindingSpriteTemplate",1,4,0,16,{variant},{repeats}],["delay",1000],["end"]]}}}}"#);
            let d:MoveAnimsDb=serde_json::from_str(&text).unwrap();let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();a.species=["DRATINI".into(),"PIDGEY".into()];for _ in 0..10 {if !a.sprites.is_empty() {break;}a.tick();}
            for _ in 0..30 {assert_eq!(a.sprites.len(),1);let sp=&a.sprites[0];assert!(!sp.default_lifetime);assert_eq!(sp.anchor_override,Some(ANIM_TARGET));let aff=sp.affine.as_ref().unwrap();assert!(aff.paused);assert_eq!((aff.x_scale,aff.y_scale),(if variant==0 {256}else {-256},256));a.tick();}
            a.args[7]=0xffff;let mut frames=0;let mut cycles=0;let mut last_end=false;
            while !a.sprites.is_empty() && frames<100 {let aff=a.sprites[0].affine.as_ref().unwrap();if aff.ended && !last_end {cycles+=1;}last_end=aff.ended;a.tick();frames+=1;}
            assert!(a.sprites.is_empty());assert_eq!(cycles,repeats);assert!(frames>=repeats*12 && frames<=repeats*16+1);assert_eq!(a.rng_calls,0);
            assert_eq!(template.affine.as_ref().unwrap().variants[variant as usize].len(),4);
        }}
    }
    #[test]
    fn actual_turn_trap_keeps_visible_binding_frames_past_frame_animation_end() {
        let mut a=MoveAnim::from_label(MoveAnimsDb::shared(),"General_TurnTrap",false,false,0).unwrap();a.species=["DRATINI".into(),"PIDGEY".into()];a.bind_battle_animation_arg(35);
        for _ in 0..18 {a.tick();}assert!(!a.sprites.is_empty());assert!(a.sprites.iter().all(|s|s.template=="gConstrictBindingSpriteTemplate" && !s.default_lifetime));
        for sp in &a.sprites {let aff=sp.affine.as_ref().unwrap();assert!(aff.paused);assert_eq!(aff.y_scale,256);}
        for _ in 0..100 {if a.is_done() {break;}a.tick();}assert!(a.is_done());
    }
}

#[cfg(test)]
mod constrict_binding_original_tests {
    use super::*;
    #[test]
    fn binding_pause_repeat_and_destroy_match_original_callbacks_with_external_affine_flags() {
        let rows:Vec<Vec<i32>>=include_str!("../../../tests/fixtures/constrict_binding_original.csv").lines().map(|l|l.split(',').map(|v|v.parse().unwrap()).collect()).collect();
        for id in 0..18 {
            let case:Vec<_>=rows.iter().filter(|v|v[0]==id).collect();let variant=case[0][1];let repeats=case[0][2];
            let text=format!(r#"{{"moves":{{"TEST":{{"id":1,"entry":"E"}}}},"labels":{{"E":[["createsprite","gConstrictBindingSpriteTemplate",1,4,0,16,{variant},{repeats}],["delay",1000],["end"]]}}}}"#);
            let d:MoveAnimsDb=serde_json::from_str(&text).unwrap();let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();a.tick();
            // Creation includes the native init and this frame's callback;
            // start the injected flag sequence with Step1 awaiting its signal.
            for v in case {
                a.args[7]=if v[5]>0 {-1}else {0};
                if let Some(sp)=a.sprites.first_mut() {sp.affine.as_mut().unwrap().ended=v[6]>0;}
                a.tick();assert_eq!(!a.sprites.is_empty(),v[7]>0,"case{id} frame{}",v[4]);
                if let Some(sp)=a.sprites.first() {let aff=sp.affine.as_ref().unwrap();assert_eq!(aff.paused,v[8]>0);assert_eq!(aff.anim_num as i32,v[10]);let SpriteMachine::ConstrictBinding {repeats,..}=&sp.machine else {panic!("ported binding callback");};assert_eq!(*repeats,v[9]);}
            }
        }
    }
}

#[cfg(test)]
mod doubles_layout_tests {
    use super::*;
    fn script(commands:serde_json::Value)->MoveAnimsDb {
        serde_json::from_value(serde_json::json!({"moves":{"TEST":{"id":1,"entry":"E"}},"labels":{"E":commands}})).unwrap()
    }
    #[test]
    fn all_sixteen_actor_target_pairs_have_independent_anchors() {
        let db=script(serde_json::json!([["invisible",1],["delay",2],["end"]]));
        let centers=[(32,80),(200,40),(90,88),(152,32)];
        for attacker in 0..4 {for target in 0..4 {
            let mut anim=MoveAnim::new(&db,"TEST",attacker%2==0,target%2==0,0).unwrap();
            anim.set_doubles(attacker,target,std::array::from_fn(|_|"CHARMANDER".into()));
            for (side,id) in [(0,attacker),(1,target),(2,attacker^2),(3,target^2)] {
                assert_eq!((anim.anchor(side).x,anim.anchor(side).y),centers[id]);
            }
            anim.tick();
            for id in 0..4 {assert_eq!(anim.battler_draw_state(id).2,id==target,"attacker {attacker},target {target},id {id}");}
        }}
    }
    #[test]
    fn right_partner_shake_and_palette_selection_use_actual_ids() {
        let db=script(serde_json::json!([["createvisualtask","AnimTask_ShakeMon",2,2,3,0,3,1],["waitforvisualfinish"],["end"]]));
        let mut anim=MoveAnim::new(&db,"TEST",true,false,0).unwrap();
        anim.set_doubles(0,3,std::array::from_fn(|_|"CHARMANDER".into()));
        let mut moved=false;
        for _ in 0..25 {anim.tick();let state=anim.battler_draw_state(2);moved|=state.0!=0;assert_eq!(anim.battler_draw_state(0).0,0);}
        assert!(moved);assert!(anim.is_done());assert_eq!(anim.shakes[2], [0, 0]);
        anim.palette_fade=Some(ScriptFade::begin(F_PAL_ATTACKER|F_PAL_DEF_PARTNER,0,8,8,0,false,0,3,true));
        let fade=anim.script_fade().unwrap();
        assert_eq!(fade.mask,(1<<16)|(1<<17));
        assert_eq!(anim.shake_slot(ShakeKind::Mon2,5),Some(2));
        assert_eq!(anim.shake_slot(ShakeKind::Mon2,7),Some(3));
    }
}
