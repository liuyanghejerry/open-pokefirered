
    /// Literal original callbacks and BeginAnim/ContinueAnim, pinned at
    /// 037335f4c725d7c9aecdac87066f2002b4bd7e14. See fixture provenance for
    /// admitted coordinates, destruction and affine-restart host leaves.
    fn present_original_rows() -> Vec<serde_json::Value> {
        include_str!("../../../../../assets/recreation-battle-pp/present-animation-native/trace.jsonl")
            .lines().map(|line|serde_json::from_str(line).unwrap()).collect()
    }

    #[test]
    fn native_present_signed_query_destroys_immediately_and_takes_both_branches() {
        let d=db(r#"{"E":[["createvisualtask","AnimTask_IsHealingMove",2],["waitforvisualfinish"],["jumprettrue","HEAL"],["setarg",15,19],["end"]],"HEAL":[["setarg",15,29],["end"]]}"#);
        for row in present_original_rows().into_iter().filter(|r|r["kind"]=="query") {
            let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();
            a.move_damage=row["damage"].as_i64().unwrap() as i32;
            a.args[7]=919;
            a.tick();
            let expected=row["result"].as_i64().unwrap() as i32;
            assert_eq!((a.args[7],a.args[15]),(expected,if expected==1 {29}else{19}));
            assert!(a.visual_tasks.is_empty() && a.is_done(),"query does not occupy a visual-task gate");
            assert_eq!((a.rng_calls,row["destroyed"].as_u64().unwrap()),(0,1));
        }
    }

    #[test]
    fn native_present_original_bag_particle_and_tail_callbacks_all_positions() {
        let rows=present_original_rows();
        let positions=[(40,80),(200,40),(72,88),(168,48)];
        let mut checked=0;
        for actor in 0..4 {for target in 0..4 {
            if actor==target {continue;}
            for (kind,template,args) in std::iter::once(("bag","gPresentSpriteTemplate",vec![0,-5,10,2,-1]))
                .chain((-32..=32).step_by(8).map(|x|("heal","gPresentHealParticleSpriteTemplate",vec![x,32,-3,1])))
                .chain([("blue","gHealingBlueStarSpriteTemplate",vec![-15,10,1,0]),("explosion","gExplosionSpriteTemplate",vec![24,-24,1,1])]) {
                let d=db(&format!(r#"{{"E":[["createsprite","{template}",1,4,{}],["waitforvisualfinish"],["end"]]}}"#,args.iter().map(i32::to_string).collect::<Vec<_>>().join(",")));
                let mut a=MoveAnim::new(&d,"TEST",actor&1==0,target&1==0,0).unwrap();
                a.bind_double_participants(actor,target,std::array::from_fn(|_|String::new()));
                for (id,(x,y)) in positions.into_iter().enumerate() {a.battlers[id]=BattlerAnchor {x,y,x2:0,y2:0};}
                let mut callbacks=0;
                let mut rng = firered_data::EncounterRng::from_native_state(0);
                for row in rows.iter().filter(|r|r["kind"]==kind && r["actor"]==actor && r["target"]==target && r["arg0"]==args[0]) {
                    // The C probe samples CreateSpriteAndAnimate before the
                    // first AnimateSprites pass, then each individual callback.
                    a.native_main_callback_shared(&mut rng);
                    assert_eq!(row["callback"].as_u64(),Some(callbacks));callbacks+=1;
                    checked+=1;
                    let alive=row["alive"]==1;
                    assert_eq!(a.sprites.len(),usize::from(alive),"{kind} actor{actor} target{target} cb{}",callbacks-1);
                    if alive {
                        let sp=&a.sprites[0];
                        assert!(!sp.default_lifetime);
                        let side=sp.anchor_override.unwrap_or(sp.side);
                        let base=a.anchor(side);
                        let offset=MoveAnim::offset(sp);
                        let coord=(base.coord_x()+i32::from(sp.x)+offset.0,a.pic_offset_y_side(side)+i32::from(sp.y)+offset.1);
                        assert_eq!(coord,(row["x"].as_i64().unwrap() as i32,(row["y"].as_i64().unwrap()+row["y2"].as_i64().unwrap()) as i32),"{kind} actor{actor} target{target} cb{}",callbacks-1);
                        match &sp.machine {
                            SpriteMachine::PresentBag(bag) => {
                                let data:Vec<i16>=row["data"].as_array().unwrap().iter().map(|v|v.as_i64().unwrap() as i16).collect();
                                assert_eq!(bag.data.as_slice(),data);
                                assert_eq!((bag.position.0,bag.position.1,bag.y2,bag.landed),(row["x"].as_i64().unwrap() as i16,row["y"].as_i64().unwrap() as i16,row["y2"].as_i64().unwrap() as i16,row["landed"]==1));
                                assert_eq!(sp.affine.as_ref().unwrap().anim_num,row["affine_number"].as_u64().unwrap() as usize);
                                assert_eq!(row["affine_restarts"].as_u64().unwrap(),u64::from(callbacks>71));
                            }
                            SpriteMachine::PresentHeal {count,velocity,y2,image,..} => {
                                assert_eq!((*count,*velocity,*y2),(row["data"][0].as_i64().unwrap() as i16,row["data"][1].as_i64().unwrap() as i16,row["y2"].as_i64().unwrap() as i16));
                                assert_eq!((image.state.command,image.state.delay,image.state.image,image.state.ended),(row["image_command"].as_u64().unwrap() as u8,row["image_delay"].as_u64().unwrap() as u8,row["image"].as_u64().unwrap() as u16,row["image_ended"]==1));
                            }
                            SpriteMachine::PresentOnMon {image,..} => assert_eq!((image.state.command,image.state.delay,image.state.image,image.state.ended),(row["image_command"].as_u64().unwrap() as u8,row["image_delay"].as_u64().unwrap() as u8,row["image"].as_u64().unwrap() as u16,row["image_ended"]==1)),
                            _=>panic!("native PRESENT callback"),
                        }
                    }
                    assert_eq!(a.rng_calls,0);assert!(a.sfx_log.is_empty());
                    a.native_main_cb2_shared(&mut rng);
                }
                assert!(callbacks>=18,"fixture must include actual destruction");
            }
        }}
        assert_eq!(checked,3828);
    }

    #[test]
    fn native_present_full_script_damage_and_heal_have_original_sprites_and_sound_chain() {
        let d=MoveAnimsDb::shared();
        for attacker in [true,false] {for damage in [40,0,-37] {
            let mut a=MoveAnim::new(d,"PRESENT",attacker,!attacker,0).unwrap();
            a.move_damage=damage;
            let mut rng=firered_data::EncounterRng::from_native_state(0x12345678);
            for _ in 0..1000 {
                if a.is_done() {break;}
                a.native_main_callback_shared(&mut rng);
                a.native_main_cb2_shared(&mut rng);
            }
            assert!(a.is_done());
            assert!(a.spawn_log.iter().all(|r|!r.default_lifetime),"Present must not fall back to guessed lifetimes: {:?}",a.spawn_log);
            let names:Vec<_>=a.spawn_log.iter().filter(|r|r.kind=="sprite").map(|r|r.name.as_str()).collect();
            let mut expected=vec!["gPresentSpriteTemplate"];
            if damage>0 {expected.extend(["gExplosionSpriteTemplate";5]);}
            else {expected.extend(["gPresentHealParticleSpriteTemplate";9]);expected.extend(["gHealingBlueStarSpriteTemplate";4]);}
            assert_eq!(names,expected);
            let se:Vec<_>=a.sfx_log.iter().map(|s|s.song).collect();
            let id=|name:&str|i32::from(firered_data::sfx::lookup_name(name).unwrap().id);
            let mut expected_se=vec![id("SE_M_TAIL_WHIP"),id("SE_M_BUBBLE2"),id("SE_M_BUBBLE2"),id("SE_M_BUBBLE2")];
            expected_se.extend(if damage>0 {vec![id("SE_M_SELF_DESTRUCT");5]}else{vec![id("SE_M_MORNING_SUN"),id("SE_M_ABSORB_2")]});
            assert_eq!(se,expected_se);
            let from=if attacker {-64}else{63};let to=if attacker {63}else{-63};
            assert_eq!(a.sfx_log.iter().take(4).map(|s|s.pan).collect::<Vec<_>>(),[from,from,0,to]);
            assert_eq!(rng.calls(),0,"these callbacks contain no Random calls");
        }}
    }

    #[test]
    fn native_mon_blend_callback_walk_and_palette_transfer_all_roles() {
        use dotzuki_engine::render::Rgba;
        for attacker in 0..4 { for role in 0..4 { for delay in [0, 1, 2, 3, 5] {
            let target = attacker ^ 1;
            let selected = role_slot(role, attacker, target);
            let d = db(&format!(r#"{{"E":[["createvisualtask","AnimTask_BlendMonInAndOut",5,{role},32767,12,{delay},2],["waitforvisualfinish"],["end"]]}}"#));
            let mut a = MoveAnim::new(&d, "TEST", attacker & 1 == 0, target & 1 == 0, 0).unwrap();
            a.bind_double_participants(attacker, target, std::array::from_fn(|_| "PORYGON".into()));
            let mut callbacks = 0;
            let mut saw_peak = false;
            for _ in 0..500 {
                if a.is_done() { break; }
                let active = |a: &MoveAnim<'_>| a.visual_tasks.iter().any(|t| matches!(t.machine, TaskMachine::BlendMon(_)));
                let previous = a.mon_palette_blend;
                let present_before = active(&a);
                a.tick();
                if present_before || active(&a) { callbacks += 1; }
                assert_eq!(a.drawn_mon_palette_blend, previous, "VBlank transfers previous callback palette");
                let steps = callbacks / delay.max(1);
                let phase = steps % 24;
                let coefficient = if phase <= 12 { phase } else { 24 - phase };
                if callbacks > 0 {
                    assert_eq!(a.mon_palette_blend[selected], if steps == 0 { None } else { Some((coefficient as u8, [31; 3])) });
                    saw_peak |= coefficient == 12;
                }
                for other in 0..4 { if other != selected { assert_eq!(a.mon_palette_blend[other], None); } }
                let base = Rgba::rgb(32, 64, 96);
                let expected = previous[selected].map_or(base, |(v, c)| crate::fade::blend_rgb_target(base, c, v));
                let got = a.mon_palette_pixel(base, selected);
                assert_eq!((got.r,got.g,got.b,got.a), (expected.r,expected.g,expected.b,expected.a));
                assert_eq!(a.rng_calls, 0);
            }
            assert!(a.is_done() && saw_peak);
            assert_eq!(callbacks, 48 * delay.max(1));
            assert!(a.spawn_log.iter().all(|row| !row.default_lifetime));
        } } }
    }

    #[test]
    fn native_mon_blend_absent_single_partner_destroys_in_init() {
        let d = db(r#"{"E":[["createvisualtask","AnimTask_BlendMonInAndOut",5,2,31,12,3,1],["waitforvisualfinish"],["end"]]}"#);
        let mut a = MoveAnim::new(&d,"TEST",true,false,0).unwrap();
        a.tick();
        assert!(a.visual_tasks.is_empty());
        assert_eq!(a.mon_palette_blend, [None; 4]);
        for _ in 0..5 { a.tick(); }
        assert!(a.is_done());
    }

    #[test]
    fn native_skill_swap_twelve_uncounted_orbs_arc_and_four_affine_sequences() {
        for attacker in 0..4 { for target in 0..4 { for role in [0, 1] {
            let d = db(&format!(r#"{{"E":[["createvisualtask","AnimTask_SkillSwap",3,{role}],["waitforvisualfinish"],["end"]]}}"#));
            let mut a = MoveAnim::new(&d, "TEST", attacker&1==0, target&1==0,0).unwrap();
            a.bind_double_participants(attacker,target,["PORYGON".into(),"CHARIZARD".into(),"ODDISH".into(),"SNORLAX".into()]);
            let source = if role==1 {target} else {attacker};
            let receiver = if role==1 {attacker} else {target};
            let edge = |anim: &MoveAnim, id: usize| {
                let (coords, _) = firered_data::battle_bg::mon_coords(anim.species_at(id));
                let (width,height) = if id&1==0 {(coords.back_w,coords.back_h)} else {(coords.front_w,coords.front_h)};
                let y=anim.battlers[id].pic_offset_y_of(anim.species_at(id),id&1==0);
                if role==1 {(anim.battlers[id].x-width as i32/2+8,y-height as i32/2+8)}
                else {(anim.battlers[id].x+width as i32/2-8,y+height as i32/2-8)}
            };
            let start=edge(&a,source);let end=edge(&a,receiver);
            let mut calls=0;let mut born=Vec::new();let mut max_age=0;
            for _ in 0..200 {
                if a.is_done(){break;}
                if a.visual_tasks.iter().any(|t|matches!(t.machine,TaskMachine::SkillSwap {..})){calls+=1;}
                a.tick();
                for orb in a.sprites() {
                    assert_eq!(orb.template,"sSkillSwapOrbSpriteTemplate");
                    assert!(!orb.counted && !orb.default_lifetime);
                    assert_eq!((orb.rank(),orb.subpriority),(512,0));
                    let affine=orb.affine.as_ref().expect("all four original affine tables extracted");
                    if orb.age==0 {born.push((calls,affine.anim_num));}
                    let age=orb.age as i32;max_age=max_age.max(age);assert!(age<=16);
                    let delta=|distance:i32| {
                        let v=((distance.abs()<<8)&65535)/16;
                        let v=if distance<0 {v|1} else {v&!1};
                        let x=((v*age)&65535)>>8;
                        if distance<0 {-x} else {x}
                    };
                    let x=delta(end.0-start.0);
                    let y=delta(end.1-start.1)+firered_data::trig::sin_scaled((age*8) as u8,if role==1 {-10} else {10});
                    assert_eq!(MoveAnim::offset(orb),(x,y));
                    assert_eq!((a.anchor(role).coord_x()+orb.x as i32,a.pic_offset_y_side(role)+orb.y as i32),start);
                    // RunTasks creates all twelve children after AnimateSprites.
                    // The initial orb has the same unscaled birth matrix.
                    let expected_scale=if age==0 {
                        256
                    } else if affine.anim_num==0 {
                        if age<=8 {256-8*age} else {192+8*(age-8)}
                    } else {
                        let v=affine.anim_num as i32;
                        let down=8-2*v;let elapsed=age-1;
                        let down_steps=elapsed.min(down);let up_steps=(elapsed-down).clamp(0,8);let final_steps=(elapsed-down-8).max(0);
                        (272-32*v)-8*down_steps+8*up_steps-8*final_steps
                    };
                    assert_eq!((affine.x_scale,affine.y_scale,affine.rotation),(expected_scale,expected_scale,0));
                }
                assert_eq!(a.rng_calls,0);
            }
            assert!(a.is_done() && a.sprites().is_empty());
            assert_eq!(calls,95);assert_eq!(max_age,16);
            assert_eq!(born,(0..12).map(|i|(7*i,i as usize&3)).collect::<Vec<_>>());
            assert!(a.spawn_log.iter().all(|r|!r.default_lifetime));
        } } }
    }

    #[test]
    fn native_role_play_silhouette_thirty_fade_nine_matrix_and_cleanup_callbacks() {
        for actor in 0..4 { for target in 0..4 {
            let d=db(r#"{"E":[["createvisualtask","AnimTask_RolePlaySilhouette",2],["waitforvisualfinish"],["end"]]}"#);
            let mut a=MoveAnim::new(&d,"TEST",actor&1==0,target&1==0,0).unwrap();
            a.bind_double_participants(actor,target,["PORYGON".into(),"CHARIZARD".into(),"SEAKING".into(),"SQUIRTLE".into()]);
            let expected_species=a.species_at(target).to_string();
            let (coords,_)=firered_data::battle_bg::mon_coords(&expected_species);
            let back=actor&1==0;
            let x=a.battlers[actor].x+if back {-20} else {20};
            // Additional sprite uses raw Y+source picture offset; no elevation, +8 or cap104.
            let y=a.battlers[actor].y+if back {coords.back_y as i32} else {coords.front_y as i32};
            let mut callbacks=0;
            let mut display_tick = 0;
            for _ in 0..100 {
                if a.is_done(){break;}
                // The initializer reaches RunTasks in its birth frame.
                if display_tick == 0 || a.visual_tasks.iter().any(|t|matches!(t.machine,TaskMachine::RolePlay {..})){callbacks+=1;}
                a.tick();
                display_tick += 1;
                if (3..=40).contains(&display_tick) {
                    let shown = a.drawn_role_play().expect("two-stage matrix upload");
                    let matrix = (display_tick - 32).max(0);
                    assert_eq!((shown.x_scale, shown.y_scale), (256-16*matrix, 256+128*matrix));
                    let alpha = (display_tick - i32::from(display_tick < 21)) / 3;
                    assert_eq!(shown.alpha, alpha.min(10) as u8);
                } else {
                    assert!(a.drawn_role_play().is_none());
                }
                if callbacks<39 {
                    let p=a.role_play.as_ref().expect("sprite remains until ninth matrix update");
                    assert_eq!((&p.species,p.back,p.x,p.y,p.priority),(&expected_species,back,x,y,if actor==0||actor==3 {2}else{1}));
                    assert_eq!(p.alpha,(callbacks/3).min(10) as u8);
                    let matrix=(callbacks-30).max(0);
                    assert_eq!((p.x_scale,p.y_scale,p.double_size),(256-16*matrix,256+128*matrix,matrix>0));
                    assert_eq!(a.alpha_blend(),Some((p.alpha,16-p.alpha)));
                } else {
                    assert!(a.role_play.is_none());
                    assert_eq!(a.alpha_blend(),if callbacks==39 {Some((10,6))}else{None});
                }
                assert_eq!(a.rng_calls,0);
            }
            assert!(a.is_done() && a.drawn_role_play().is_none());
            assert_eq!(callbacks,40);assert!(a.spawn_log.iter().all(|s|!s.default_lifetime));
        } }
    }

    #[test]
    fn native_battle_palette_controller_writes_each_coefficient_and_retains_target() {
        for actor in 0..4 { for target in 0..4 { for (start,end) in [(0,16),(16,0)] {
            let d=db(&format!(r#"{{"E":[["createvisualtask","AnimTask_BlendBattleAnimPal",10,4,2,{start},{end},32767],["waitforvisualfinish"],["end"]]}}"#));
            let mut a=MoveAnim::new(&d,"TEST",actor&1==0,target&1==0,0).unwrap();
            a.bind_double_participants(actor,target,std::array::from_fn(|_|"PORYGON".into()));
            let mut callbacks=0;
            for _ in 0..100 {
                if a.is_done(){break;}
                if a.visual_tasks.iter().any(|t|matches!(t.machine,TaskMachine::BattlePal(_))){callbacks+=1;}
                let previous=a.mon_palette_blend;a.tick();assert_eq!(a.drawn_mon_palette_blend,previous);
                if a.frame == 1 { callbacks += 1; } // RunTasks on the creation frame
                let expected=if callbacks<2 {None} else {let n=((callbacks-2)/3).min(16);Some((if start==0 {n}else{16-n} as u8,[31;3]))};
                assert_eq!(a.mon_palette_blend[target],expected);
                for other in 0..4 {if other!=target {assert_eq!(a.mon_palette_blend[other],None);}}
                assert_eq!(a.rng_calls,0);
            }
            assert!(a.is_done());assert_eq!(callbacks,50);
            assert_eq!(a.drawn_mon_palette_blend[target],Some((end as u8,[31;3])));
            assert!(a.spawn_log.iter().all(|r|!r.default_lifetime));
        } } }
        // delay=0 chains the initial write and deletes immediately if already at target.
        let d=db(r#"{"E":[["createvisualtask","AnimTask_BlendBattleAnimPal",10,4,0,7,7,31],["waitforvisualfinish"],["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();a.tick();
        assert_eq!(a.mon_palette_blend[1],Some((7,[31,0,0])));assert!(a.visual_tasks.is_empty());
    }

    #[test]
    fn native_monbg_maps_actual_partner_banks_and_releases_obj_before_bg_tasks() {
        for actor in 0..4 {for target in 0..4 {for role in 0..4 {
            let d=db(&format!(r#"{{"E":[["monbg",{role}],["delay",10],["clearmonbg",{role}],["end"]]}}"#));
            let mut a=MoveAnim::new(&d,"TEST",actor&1==0,target&1==0,0).unwrap();
            a.bind_double_participants(actor,target,std::array::from_fn(|_|"PORYGON".into()));
            let primary=if role==0||role==2 {actor}else{target};
            a.tick();assert_eq!(a.mon_bg_task,[true,true]);
            let mut restored_with_bg=false;
            for _ in 0..40 {
                if a.is_done(){break;}
                a.tick();
                let copies:Vec<_>=a.drawn_mon_bg_copies().collect();
                for copy in copies {
                    assert!(copy.id==primary||copy.id==primary^2);
                    assert_eq!(copy.bank,if copy.id==1||copy.id==2 {8}else{9});
                    if !a.battler_hidden(copy.id) {restored_with_bg=true;}
                }
            }
            assert!(a.is_done() && restored_with_bg);
            assert!(a.mon_bg_copies.iter().all(Option::is_none));assert_eq!(a.mon_bg_hidden,[false;4]);
        } } }
    }

    #[test]
    fn native_monbg_copies_faded_obj_palette_one_callback_before_display() {
        let d=db(r#"{"E":[["monbg",2],["createvisualtask","AnimTask_BlendBattleAnimPal",10,4,2,0,16,32767],["waitforvisualfinish"],["clearmonbg",2],["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,true,0).unwrap();
        a.bind_double_participants(0,2,std::array::from_fn(|_|"PORYGON".into()));
        let mut last=None;let mut saw_white=false;
        for _ in 0..100 {
            if a.is_done(){break;}
            let before=a.mon_palette_blend[2];a.tick();
            if let Some(copy)=a.drawn_mon_bg_copies().find(|p|p.id==2) {
                assert_eq!(copy.palette,last);
                saw_white|=copy.palette==Some((16,[31;3]));
                if a.battler_hidden(2) {assert!(copy.follow);}
            }
            last=before;assert_eq!(a.rng_calls,0);
        }
        assert!(a.is_done() && saw_white);
    }

    #[test]
    fn native_role_play_reads_priority_reset_by_monbg_for_all_actual_positions() {
        for actor in 0..4 {for target in 0..4 {
            let d=db(r#"{"E":[["monbg",2],["createvisualtask","AnimTask_RolePlaySilhouette",2],["waitforvisualfinish"],["clearmonbg",2],["end"]]}"#);
            let mut a=MoveAnim::new(&d,"TEST",actor&1==0,target&1==0,0).unwrap();
            a.bind_double_participants(actor,target,std::array::from_fn(|_|"PORYGON".into()));
            a.tick();assert_eq!(a.role_play.as_ref().unwrap().priority,2);
            for _ in 0..100 {if a.is_done(){break;}a.tick();}
            assert!(a.is_done());
        } }
    }

    #[test]
    fn native_task_priorities_override_creation_order_and_equal_priority_is_stable() {
        for actor in 0..4 {for (first,second,expected) in [(20,2,[31,0,0]),(2,20,[0,31,0]),(10,10,[0,31,0])] {
            let d=db(&format!(r#"{{"E":[["createvisualtask","AnimTask_BlendBattleAnimPal",{first},2,1,16,16,31],["createvisualtask","AnimTask_BlendBattleAnimPal",{second},2,1,16,16,992],["waitforvisualfinish"],["end"]]}}"#));
            let mut a=MoveAnim::new(&d,"TEST",actor&1==0,actor&1!=0,0).unwrap();
            a.bind_double_participants(actor,actor^1,std::array::from_fn(|_|"PORYGON".into()));
            let mut rng = firered_data::EncounterRng::from_native_state(1);
            a.native_main_callback_shared(&mut rng);
            assert_eq!(a.visual_tasks.len(),2);
            a.native_main_cb2_shared(&mut rng);
            assert_eq!(a.mon_palette_blend[actor],Some((16,expected)));
            assert!(a.visual_tasks.is_empty());assert_eq!(a.rng_calls,0);
        } }
    }

    #[test]
    fn native_monbg_priority_ten_observes_lower_priority_palette_before_later_writer() {
        let d=db(r#"{"E":[["monbg",2],["createvisualtask","AnimTask_BlendBattleAnimPal",20,2,1,16,16,31],["createvisualtask","AnimTask_BlendBattleAnimPal",2,2,1,16,16,992],["waitforvisualfinish"],["clearmonbg",2],["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();
        a.bind_double_participants(0,1,std::array::from_fn(|_|"PORYGON".into()));a.tick();
        assert_eq!(a.mon_palette_blend[0],Some((16,[31,0,0])));
        assert_eq!(a.bg_palette_blend[9],Some((16,[0,31,0])));
        assert_eq!(a.mon_bg_copies[0].as_ref().unwrap().palette,Some((16,[0,31,0])));
        a.tick();assert_eq!(a.drawn_bg_palette_blend[9],Some((16,[0,31,0])));
        assert_eq!(a.bg_palette_blend[9],Some((16,[31,0,0])));
    }

    #[test]
    fn native_monbg_equal_priority_reads_by_creation_and_later_bg_write_is_not_sticky() {
        for before in [true,false] {
            let palette=r#"["createvisualtask","AnimTask_BlendBattleAnimPal",10,2,1,16,16,31]"#;
            let monbg=r#"["monbg",2]"#;
            let commands=if before {format!("{palette},{monbg}")}else{format!("{monbg},{palette}")};
            let d=db(&format!(r#"{{"E":[{commands},["waitforvisualfinish"],["clearmonbg",2],["end"]]}}"#));
            let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();a.tick();
            assert_eq!(a.bg_palette_blend[9],if before {Some((16,[31,0,0]))}else{None});
        }
        let d=db(r#"{"E":[["monbg",2],["createvisualtask","AnimTask_BlendBattleAnimPal",2,2,1,16,16,992],["createvisualtask","AnimTask_BlendBattleAnimPal",20,64,1,16,16,31744],["waitforvisualfinish"],["clearmonbg",2],["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();a.tick();
        assert_eq!(a.bg_palette_blend[9],Some((16,[0,0,31])));
        a.tick();assert_eq!(a.drawn_bg_palette_blend[9],Some((16,[0,0,31])));
        assert_eq!(a.bg_palette_blend[9],Some((16,[0,31,0])),"next copy replaces the finished BG blend task's colour");
    }

    #[test]
    fn native_monbg_initial_copy_uses_unfaded_palette_and_static_has_no_copy_task() {
        for dynamic in [true,false] {
            let command=if dynamic {"monbg"}else{"monbg_static"};
            let clear=if dynamic {"clearmonbg"}else{"clearmonbg_static"};
            let d=db(&format!(r#"{{"E":[["createvisualtask","AnimTask_BlendBattleAnimPal",2,2,0,16,16,31],["{command}",2],["delay",5],["{clear}",2],["end"]]}}"#));
            let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();a.tick();
            assert_eq!(a.mon_palette_blend[0],Some((16,[31,0,0])));assert_eq!(a.bg_palette_blend[9],None);
            a.tick();assert_eq!(a.drawn_bg_palette_blend[9],None);
            assert_eq!(a.bg_palette_blend[9],if dynamic {Some((16,[31,0,0]))}else{None});
            assert_eq!(a.rng_calls,0);
        }
    }

    #[test]
    fn shared_palette_fade_initial_upload_writes_only_its_bank_and_uploads_other_pending_colours() {
        for obj_first in [false,true] {
            let d=db(r#"{"E":[["delay",30],["end"]]}"#);
            let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();
            a.mon_palette_blend[0]=Some((16,[31,0,0]));
            a.bg_palette_blend[1]=Some((16,[0,31,0]));
            a.palette_fade=Some(ScriptFade::begin(F_PAL_BG|F_PAL_ATTACKER,0,8,8,32767,obj_first,0,1,false));
            a.flush_initial_fade();
            assert_eq!(a.drawn_mon_palette_blend[0],if obj_first {Some((8,[31;3]))}else{Some((16,[31,0,0]))});
            assert_eq!(a.drawn_bg_palette_blend[1],if obj_first {Some((16,[0,31,0]))}else{Some((8,[31;3]))});
            assert_eq!(a.palette_fade.unwrap().pending_initial,None);
        }
    }

    #[test]
    fn shared_palette_task_after_fade_replaces_it_without_layered_tint() {
        use dotzuki_engine::render::Rgba;
        for actor in 0..4 {
            // The initializer and first CB2 count toward the delay. The task
            // writes during the second CB2, after its OBJ palette fade.
            let d=db(r#"{"E":[["createvisualtask","AnimTask_BlendBattleAnimPal",2,2,2,16,16,992],["waitforvisualfinish"],["end"]]}"#);
            let mut a=MoveAnim::new(&d,"TEST",actor&1==0,actor&1!=0,0).unwrap();
            a.bind_double_participants(actor,actor^1,std::array::from_fn(|_|"PORYGON".into()));a.tick();
            a.palette_fade=Some(ScriptFade::begin(F_PAL_ATTACKER,0,8,8,32767,false,actor as u8,(actor^1) as u8,true));a.flush_initial_fade();
            a.tick(); // fade's OBJ pass writes white 8; later task writes green 16.
            assert_eq!(a.mon_palette_blend[actor],Some((16,[0,31,0])));
            a.tick();let pixel=a.mon_palette_pixel(Rgba::rgb(64,96,128),actor);
            assert_eq!((pixel.r,pixel.g,pixel.b),(0,255,0),"task wins; never green blended again with white");
            assert_eq!(a.rng_calls,0);
        }
    }

    #[test]
    fn shared_palette_fade_uses_original_colours_and_later_bg_copy_overwrites_fade() {
        for dynamic in [true,false] {
            let monbg=if dynamic {"monbg"}else{"monbg_static"};
            let clear=if dynamic {"clearmonbg"}else{"clearmonbg_static"};
            let d=db(&format!(r#"{{"E":[["{monbg}",2],["delay",10],["{clear}",2],["end"]]}}"#));
            let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();a.tick();
            a.mon_palette_blend[0]=Some((16,[31,0,0]));
            a.palette_fade=Some(ScriptFade::begin(F_PAL_ANIM_2,0,6,8,32767,true,0,1,false));a.flush_initial_fade();
            a.tick(); // main BG pass, then priority-10 copy if dynamic.
            assert_eq!(a.bg_palette_blend[9],if dynamic {Some((16,[31,0,0]))}else{Some((8,[31;3]))});
            a.tick();let copy=a.drawn_mon_bg_copies().next().unwrap();
            let c=dotzuki_engine::render::Rgba::rgb(64,96,128);let got=a.mon_bg_pixel(c,copy);
            let expected=if dynamic {dotzuki_engine::render::Rgba::rgb(255,0,0)}else{crate::fade::blend_rgb_target(c,[31;3],8)};
            assert_eq!((got.r,got.g,got.b),(expected.r,expected.g,expected.b));
        }
        // A normal fade writes from unfaded base, not the task's red source.
        let d=db(r#"{"E":[["delay",10],["end"]]}"#);let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();
        a.mon_palette_blend[0]=Some((16,[31,0,0]));
        a.palette_fade=Some(ScriptFade::begin(F_PAL_ATTACKER,0,8,8,32767,false,0,1,false));a.flush_initial_fade();a.tick();
        assert_eq!(a.mon_palette_blend[0],Some((8,[31;3])));
    }

    #[test]
    fn shared_palette_sprite_reads_active_before_main_fade_finishes() {
        let d=db(r#"{"E":[["createsprite","gSimplePaletteBlendSpriteTemplate",0,0,4,0,0,0,32767],["waitforvisualfinish"],["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();let mut caught=false;
        for _ in 0..100 {
            a.tick();
            if a.palette_fade.as_ref().is_some_and(|f|!f.active()) && !a.sprites.is_empty() {
                caught=true;a.tick();assert!(a.sprites.is_empty());break;
            }
            if a.is_done(){break;}
        }
        assert!(caught,"AnimateSprites must observe old active before UpdatePaletteFade clears it");
        assert_eq!(a.rng_calls,0);
    }

    #[test]
    fn effect_background_reads_native_palette_two_and_ignores_mon_copy_banks() {
        let d=db(r#"{"E":[["delay",100],["end"]]}"#);let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();
        for id in 0..27 {
            let image=firered_data::battle_bg::move_anim_bg(id).unwrap();assert_eq!(image.palette_bank,2);
            let c=dotzuki_engine::render::Rgba::rgb(image.pixels[0],image.pixels[1],image.pixels[2]);
            a.drawn_bg_palette_blend[2]=None;a.drawn_bg_palette_blend[8]=Some((16,[31;3]));a.drawn_bg_palette_blend[9]=Some((16,[31;3]));
            let got=a.bg_palette_pixel(c,image.palette_bank);assert_eq!((got.r,got.g,got.b),(c.r,c.g,c.b));
            a.drawn_bg_palette_blend[2]=Some((16,[0;3]));let got=a.bg_palette_pixel(c,image.palette_bank);
            assert_eq!((got.r,got.g,got.b),(0,0,0));
        }
    }

    #[test]
    fn effect_background_swaps_only_after_black_and_reloads_its_palette() {
        let d=db(r#"{"E":[["changebg",1],["fadetobg",3],["waitbgfadein"],["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();a.tick();
        let out=a.bg_fade.as_ref().unwrap().out_done;
        a.bg_palette_blend[2]=Some((16,[31,0,0]));a.bg_palette_blend[8]=Some((16,[0,31,0]));
        while a.frame<out {a.tick();assert_eq!(a.bg_state().0,Some(1));assert_eq!(a.bg_palette_blend[2],Some((16,[31,0,0])));}
        assert_eq!(a.bg_state().1,16);a.tick();assert_eq!(a.bg_state(),(Some(3),16));
        assert_eq!(a.bg_palette_blend[2],None);assert_eq!(a.bg_palette_blend[8],Some((16,[0,31,0])));
        for _ in 0..50 {if a.is_done(){break;}a.tick();}
        assert!(a.is_done());assert_eq!(a.bg_state(),(Some(3),0));assert_eq!(a.rng_calls,0);
    }

    #[test]
    fn effect_background_restore_reloads_field_banks_after_out_leg() {
        let d=db(r#"{"E":[["changebg",3],["restorebg"],["waitbgfadein"],["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();a.tick();let out=a.bg_fade.as_ref().unwrap().out_done;
        for bank in [1,2,3,8] {a.bg_palette_blend[bank]=Some((16,[31;3]));}
        while a.frame<out {a.tick();assert_eq!(a.bg_state().0,Some(3));}
        a.tick();assert_eq!(a.bg_state().0,None);
        for bank in [1,2,3] {assert_eq!(a.bg_palette_blend[bank],None);}
        assert_eq!(a.bg_palette_blend[8],Some((16,[31;3])));
    }

    #[test]
    fn psychic_palette_cycle_keeps_task_alive_without_visual_count_and_rotates_only_faded() {
        let d=db(r#"{"E":[["changebg",3],["createvisualtask","AnimTask_SetPsychicBackground",2],["delay",10],["setarg",7,65535],["delay",1],["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();a.tick();let base=a.raw_bg_base[2].unwrap();
        assert_eq!(a.gate_view().visual_tasks,0);assert_eq!(a.visual_tasks.len(),1);assert!(!a.visual_tasks[0].counted);
        for _ in 0..2 {a.tick();assert_eq!(a.raw_bg_faded[2],Some(base));}
        a.tick();let mut rotated=base;rotated[1..12].rotate_right(1);
        assert_eq!(a.raw_bg_faded[2],Some(rotated));assert_eq!(a.raw_bg_base[2],Some(base));
        assert_eq!(a.drawn_raw_bg[2],Some(base));a.tick();assert_eq!(a.drawn_raw_bg[2],Some(rotated));
        for _ in 0..100 {if a.is_done(){break;}a.tick();}
        assert!(a.is_done());assert!(a.visual_tasks.is_empty());assert_eq!(a.rng_calls,0);
    }

    #[test]
    fn psychic_palette_cycle_stops_after_its_last_rotation_and_white_variant_rotates_base() {
        for white in [false,true] {
            let task=if white {"AnimTask_FadeScreenToWhite"}else{"AnimTask_SetPsychicBackground"};
            let d=db(&format!(r#"{{"E":[["changebg",3],["createvisualtask","{task}",2],["delay",100],["end"]]}}"#));
            let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();a.tick();let base=a.raw_bg_base[2].unwrap();
            a.tick();a.tick();a.args[7]=65535;a.tick();let mut rotated=base;rotated[1..12].rotate_right(1);
            assert!(a.visual_tasks.is_empty());assert_eq!(a.raw_bg_faded[2],Some(rotated));
            assert_eq!(a.raw_bg_base[2],Some(if white {rotated}else{base}));
            for i in [0,12,13,14,15] {assert_eq!(rotated[i],base[i]);}
            assert_eq!(a.gate_view().visual_tasks,0);assert_eq!(a.rng_calls,0);
        }
    }

    #[test]
    fn psychic_palette_fade_rewrites_the_cycle_from_unfaded_base_and_rejects_rgb_inference() {
        let d=db(r#"{"E":[["changebg",3],["createvisualtask","AnimTask_SetPsychicBackground",2],["delay",100],["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();for _ in 0..4 {a.tick();}
        let base=a.raw_bg_base[2].unwrap();assert_ne!(a.raw_bg_faded[2],Some(base));
        a.palette_fade=Some(ScriptFade::begin(F_PAL_BG,0,6,8,32767,true,0,1,false));a.flush_initial_fade();a.tick();
        let expected=base.map(|c|{let r=((c&31)+31)/2;let g=(((c>>5)&31)+31)/2;let b=(((c>>10)&31)+31)/2;r|(g<<5)|(b<<10)});
        assert_eq!(a.raw_bg_faded[2],Some(expected));assert_eq!(a.raw_bg_base[2],Some(base));
        // Distinct indices with the same initial RGB must still select their
        // own cycled entries; a colour-to-index map would merge these.
        let mut image=firered_data::battle_bg::move_anim_bg(3).unwrap();image.indices=&[1,2];image.pixels=&[40,40,40,255,40,40,40,255];image.width=2;image.height=1;
        let mut palette=[0;16];palette[1]=31;palette[2]=31<<10;a.drawn_raw_bg[2]=Some(palette);
        let r=a.effect_background_pixel(&image,0,0).unwrap();let b=a.effect_background_pixel(&image,1,0).unwrap();
        assert_eq!((r.r,r.g,r.b),(255,0,0));assert_eq!((b.r,b.g,b.b),(0,0,255));
    }

    #[test]
    fn sliding_bg_matches_original_c_signed_q8_all_roles_and_stop() {
        let text=include_str!("../../../tests/fixtures/sliding_bg_original.csv");
        let rows:Vec<Vec<i32>>=text.lines().skip(1).map(|row|row.split(',').map(|c|c.parse().unwrap()).collect()).collect();
        for case in rows.chunks(301) {
                let v=&case[0];
                let script=format!(r#"{{"E":[["changebg",18],["createvisualtask","AnimTask_StartSlidingBg",2,{},{},{},-1],["delay",1000],["end"]]}}"#,v[3],v[4],v[2]);
                let d=db(&script);let mut a=MoveAnim::new(&d,"TEST",v[1]&1==0,false,0).unwrap();
                a.double_participants=Some((v[1] as usize,(v[1] as usize)^1,["CHARMANDER".into(),"SQUIRTLE".into(),"BULBASAUR".into(),"PIKACHU".into()]));
            for v in case {
            let old_scroll=a.bg_scroll;
            if v[5]==301 {a.args[7]=65535;}
            a.tick();
            assert_eq!(a.bg_scroll,[v[6] as i16,v[7] as i16],"original C row {v:?}");
            assert_eq!(a.bg_small_screen,v[11]!=0);assert_eq!(a.drawn_bg_scroll,old_scroll);
            assert_eq!(a.visual_tasks.len(),v[10] as usize);
            if let Some(task)=a.visual_tasks.first() {
                assert_eq!(task.priority,v[12] as u8);assert!(!task.counted);
                if let TaskMachine::SlidingBg {accumulator,..}=task.machine {assert_eq!(accumulator,[v[8] as i16,v[9] as i16]);}
                else {panic!("wrong task");}
            }
            assert_eq!(a.gate_view().visual_tasks,v[13] as usize);assert_eq!(a.rng_calls,0);
            }
        }
    }

    #[test]
    fn sliding_bg_uses_full_native_screen_and_restores_on_stop() {
        let d=db(r#"{"E":[["changebg",18],["createvisualtask","AnimTask_StartSlidingBg",5,-2304,768,1,-1],["delay",1000],["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();let image=firered_data::battle_bg::move_anim_bg(18).unwrap();assert_eq!(image.screen_len(),65536);
        for _ in 0..100 {
            a.tick();let (scroll,small)=a.drawn_bg_scroll_state();
            if !small {continue;}
            for (x,y) in [(0,0),(239,0),(0,111),(239,111),(137,58)] {
                let sx=(x as i32+scroll[0] as i32).rem_euclid(256) as usize;
                let sy=(y as i32+scroll[1] as i32).rem_euclid(256) as usize;
                let pixel=image.screen_pixel(sx, sy);assert_eq!(pixel>>4,2);
                let expected=image.palette[(pixel&15) as usize];
                let got=a.effect_background_pixel(&image,x,y);
                if pixel&15==0 {assert!(got.is_none());}
                else {let c=got.unwrap();assert_eq!((c.r>>3) as u16|((c.g>>3) as u16)<<5|((c.b>>3) as u16)<<10,expected);}
            }
        }
        a.args[7]=-1;a.tick();assert_eq!(a.bg_scroll,[0,0]);assert!(!a.bg_small_screen && a.visual_tasks.is_empty());
        a.tick();assert_eq!(a.drawn_bg_scroll_state(),([0,0],false));
        assert_eq!(a.rng_calls,0);
    }

    #[test]
    fn sliding_bg_initial_stop_is_uncounted_and_end_never_waits_on_child() {
        let d=db(r#"{"E":[["setarg",7,65535],["createvisualtask","AnimTask_StartSlidingBg",2,0,128,0,-1],["waitforvisualfinish"],["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();a.tick();assert!(a.is_done());assert!(a.visual_tasks.is_empty());assert_eq!(a.bg_scroll,[0,0]);assert!(!a.bg_small_screen);
        let d=db(r#"{"E":[["createvisualtask","AnimTask_StartSlidingBg",5,-2304,768,0,-1],["waitforvisualfinish"],["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();a.tick();assert!(a.is_done());assert_eq!(a.gate_view().visual_tasks,0);assert_eq!(a.visual_tasks.len(),1);
    }

    #[test]
    fn stat_change_mask_selectors_match_original_c_all_ids_and_roles() {
        let d=db(r#"{"E":[["createvisualtask","AnimTask_StatsChange",5],["waitforvisualfinish"],["end"]]}"#);
        for row in include_str!("../../../tests/fixtures/stat_change_selector_original.csv").lines().skip(1) {
            let v:Vec<i32>=row.split(',').map(|x|x.parse().unwrap()).collect();
            for actor in 0..4 {for visible in [false,true] {
                let mut a=MoveAnim::new(&d,"TEST",actor&1==0,actor&1==0,0).unwrap();
                a.bind_double_participants(actor,actor,["CHARIZARD".into(),"SQUIRTLE".into(),"ODDISH".into(),"PIKACHU".into()]);
                a.bind_battle_animation_arg(v[0] as u16);let mut visibility=[true;4];visibility[actor^2]=visible;a.bind_battler_visibility(visibility);a.tick();
                if v[4]==0 {assert!(a.is_done() && a.stat_change.is_none() && a.visual_tasks.is_empty());assert!(a.sfx_log.is_empty());continue;}
                let mask=a.stat_change.unwrap();assert_eq!((mask.down as i32,mask.stat as i32,mask.sharp as i32),(v[1],v[2],v[3]),"original selector {row}");
                assert_eq!(mask.higher_partner,if matches!(actor,0|3)&&visible {Some(actor^2)}else{None});assert!(!mask.enabled);
                assert_eq!(a.gate_view().visual_tasks,1);assert!(a.drawn_stat_change().is_none());assert_eq!(a.rng_calls,0);
                a.tick();assert!(!a.stat_change.unwrap().enabled);a.tick();assert!(a.stat_change.unwrap().enabled);assert_eq!(a.raw_bg_faded[8],Some(firered_data::battle_bg::stat_change_mask_palette(v[2] as u8)));
                assert_eq!(a.sfx_log.last().map(|s|(s.frame,s.song,s.pan)),Some((3,if v[1]==1 {238}else{232},if actor&1==0 {-64}else{64})));
                assert_eq!(a.stat_change.unwrap().scroll,[if v[1]==1 {64}else{0},0]);
            }}
        }
    }

    #[test]
    fn stat_change_mask_step_matches_original_c_fade_hold_scroll_cleanup() {
        let d=db(r#"{"E":[["createvisualtask","AnimTask_StatsChange",5],["waitforvisualfinish"],["end"]]}"#);
        let rows:Vec<Vec<i32>>=include_str!("../../../tests/fixtures/stat_change_step_original.csv").lines().skip(1).map(|row|row.split(',').map(|x|x.parse().unwrap()).collect()).collect();
        let mut start=0;
        for (sharp,down) in [(false,false),(false,true),(true,false),(true,true)] {
            let length=if sharp {83}else{61};let case=&rows[start..start+length];start+=length;
            let mut a=MoveAnim::new(&d,"TEST",true,true,0).unwrap();a.bind_battle_animation_arg(match (sharp,down) {(false,false)=>55,(false,true)=>57,(true,false)=>56,(true,true)=>58});a.tick();a.tick();a.tick();
            for v in case {
                let old=a.stat_change.unwrap();a.tick();assert_eq!(a.drawn_stat_change().unwrap().scroll,old.scroll);assert_eq!(a.drawn_stat_change().unwrap().alpha,old.alpha);
                if v[6]!=0 {
                    let mask=a.stat_change.unwrap();assert_eq!(mask.scroll[1] as i32,v[3]);assert_eq!(mask.alpha as i32,v[4]);assert_eq!(!mask.enabled,v[5]!=0);
                    match a.visual_tasks[0].machine {TaskMachine::StatsChange {phase,counter,held}=>assert_eq!((phase as i32,counter as i32,held as i32),(v[7]+3,v[8],v[9])),_=>panic!("wrong stats task")}
                } else {assert!(a.stat_change.is_none() && a.visual_tasks.is_empty());assert_eq!(old.scroll[1]+if down {-3}else{3},v[3] as i16);}
                assert_eq!(a.rng_calls,0);
            }
            assert!(a.is_done() && !a.drawn_stat_change().unwrap().enabled);assert_eq!(a.frame,if sharp {86}else{64});
        }
    }

    #[test]
    fn minimize_callback_and_clones_match_original_c_all_roles_and_y_offsets() {
        let rows:Vec<Vec<&str>>=include_str!("../../../tests/fixtures/minimize_original.csv").lines().skip(1).map(|r|r.split(',').collect()).collect();
        let clones=|text:&str|->Vec<Vec<i32>> {if text.is_empty(){Vec::new()}else{text.split('|').map(|r|r.split(':').map(|x|x.parse().unwrap()).collect()).collect()}};
        for case in rows.chunks(151) {
            let actor:usize=case[0][0].parse().unwrap();let delta:i32=case[0][1].parse().unwrap();let mut b=BattlerAnchor{x:0,y:0,x2:0,y2:0};
            let mut m=MinimizeAnimation {actor,matrix:256,clones:Vec::new(),phase:0,counter:0,cycles:0,born:0,height:64-delta*2,base_subpriority:[30,40,20,50][actor]};
            let list=|m:&MinimizeAnimation|m.clones.iter().map(|c|vec![c.matrix,c.offset[1],c.remaining as i32,c.subpriority,c.serial as i32]).collect::<Vec<_>>();
            for v in case {
                if v[2]!="1" {m.children();}
                assert_eq!(m.matrix,v[10].parse::<i32>().unwrap());assert_eq!(b.y2,v[11].parse::<i32>().unwrap());assert_eq!(list(&m),clones(v[12]));
                let alive=m.step(&mut b);assert_eq!(alive,v[8]=="1");
                assert_eq!((m.phase as i32,m.counter as i32,m.cycles as i32,m.matrix,b.y2),(v[3].parse().unwrap(),v[4].parse().unwrap(),v[5].parse().unwrap(),v[6].parse().unwrap(),v[7].parse().unwrap()));
                assert_eq!(list(&m),clones(v[9]));
            }
            assert_eq!(m.born,9);assert!(m.clones.is_empty());assert_eq!((m.matrix,b.y2),(256,0));
        }
    }

    #[test]
    fn minimize_interpreter_birth_snapshot_and_last_visual_gate_are_native() {
        let d=db(r#"{"E":[["setalpha",10,8],["createvisualtask","AnimTask_Minimize",2],["waitforvisualfinish"],["blendoff"],["end"]]}"#);
        for actor in 0..4 {
            let mut a=MoveAnim::new(&d,"TEST",actor&1==0,actor&1==0,0).unwrap();a.bind_double_participants(actor,actor,["CHARIZARD".into(),"SQUIRTLE".into(),"ODDISH".into(),"PIKACHU".into()]);
            a.tick();assert!(a.drawn_minimize().is_none());assert_eq!(a.minimize.as_ref().unwrap().matrix,296);assert_eq!(a.minimize.as_ref().unwrap().clones[0].remaining,16);
            a.tick();assert!(a.drawn_minimize().is_none());
            a.tick();let drawn=a.drawn_minimize().unwrap();assert_eq!(drawn.matrix,296);assert_eq!(drawn.clones[0].remaining,15);
            while a.frame<151 {a.tick();assert_eq!(a.rng_calls,0);}
            assert!(a.minimize.is_none() && !a.is_done());assert_eq!(a.battlers[actor].y2,0);a.tick();assert!(a.is_done());assert_eq!(a.frame,152);assert_eq!(a.gate_view().visual_tasks,0);
        }
    }

    #[test]
    fn minimize_clones_use_top_obj_priority_direct_matrix_and_bg_only_blending() {
        use crate::battle::{draw_minimize_clones,MinimizeOccluder};
        use dotzuki_engine::{render::{FrameBuffer,Rgba},render_config::RenderConfig};
        let d=db(r#"{"E":[["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,true,0).unwrap();
        let art:Vec<u8>=(0..4096).flat_map(|_|[248,0,0,255]).collect();
        let bg=FrameBuffer::new(RenderConfig::new(240,160),Rgba::rgb(0,0,248)).data;
        for actor in 0..4 {
            let sub=[30,40,20,50][actor];
            a.drawn_minimize=Some(MinimizeAnimation {actor,matrix:512,clones:vec![
                MinimizeClone {matrix:256,offset:[0,0],subpriority:sub,remaining:15,serial:1},
                MinimizeClone {matrix:512,offset:[0,0],subpriority:sub-1,remaining:12,serial:2}],
                phase:0,counter:7,cycles:0,born:2,height:64,base_subpriority:sub});
            let make_fb=||FrameBuffer::new(RenderConfig::new(240,160),Rgba::rgb(0,248,0));
            let mut fb=make_fb();draw_minimize_clones(&mut fb,&a,(20,20),&art,&bg,&[]);
            // Both clones overlap here: only the frontmost OBJ blends with BG.
            assert_eq!(fb.get_pixel(52,52),Some(Rgba::rgb(154,0,123)));
            assert_eq!(fb.get_pixel(21,21),Some(Rgba::rgb(154,0,123)));
            assert_eq!(fb.get_pixel(19,19),Some(Rgba::rgb(0,248,0)));
            let mut fb=make_fb();let parent=MinimizeOccluder {rank:512+sub,origin:(20,20),matrix:512,art:&art};
            draw_minimize_clones(&mut fb,&a,(20,20),&art,&bg,&[parent]);
            // A newer clone has higher priority than its shrinking parent.
            assert_eq!(fb.get_pixel(52,52),Some(Rgba::rgb(154,0,123)));
            a.drawn_minimize.as_mut().unwrap().clones.truncate(1);
            let mut fb=make_fb();let parent=MinimizeOccluder {rank:512+sub,origin:(20,20),matrix:512,art:&art};
            draw_minimize_clones(&mut fb,&a,(20,20),&art,&bg,&[parent]);
            // The older parent wins the subpriority tie; its transparent edge does not.
            assert_eq!(fb.get_pixel(52,52),Some(Rgba::rgb(0,248,0)));
            assert_eq!(fb.get_pixel(21,21),Some(Rgba::rgb(154,0,123)));
            let mut fb=make_fb();let front=MinimizeOccluder {rank:512+sub-2,origin:(20,20),matrix:256,art:&art};
            draw_minimize_clones(&mut fb,&a,(20,20),&art,&bg,&[front]);
            assert_eq!(fb.get_pixel(21,21),Some(Rgba::rgb(0,248,0)));
        }
    }

    fn db(labels_json: &str) -> MoveAnimsDb {
        let text =
            format!(r#"{{"moves":{{"TEST":{{"id":1,"entry":"E"}}}},"labels":{labels_json}}}"#);
        serde_json::from_str(&text).expect("test db")
    }

    #[test]
    fn background_effects_preserve_the_lab_timing_and_visual_gates() {
        // First rival battle, BPRE 1.0. Active frame zero precedes the
        // script. The first inactive tick therefore equals the frame count.
        for (name, end) in [
            ("DOUBLE_TEAM", 155), ("DRAGON_DANCE", 138), ("RAPID_SPIN", 127),
            ("ACID_ARMOR", 115), ("DESTINY_BOND", 187), ("AROMATHERAPY", 396),
            ("SILVER_WIND", 189), ("SUNNY_DAY", 154), ("MIST", 323), ("WHIRLPOOL", 129),
            ("HAZE", 201), ("MIST_BALL", 212), ("SANDSTORM", 167), ("HEAT_WAVE", 167),
            ("ICY_WIND", 282), ("CAMOUFLAGE", 145), ("FAINT_ATTACK", 215),
            ("POISON_GAS", 255), ("INGRAIN", 163), ("MAGICAL_LEAF", 178),
            ("SKY_UPPERCUT", 184), ("SEISMIC_TOSS", 217), ("TAIL_GLOW", 200),
            ("CHARGE", 302), ("SHOCK_WAVE", 263), ("SUPERPOWER", 244), ("PSYCHO_BOOST", 390),
            ("BUBBLE", 256), ("BUBBLE_BEAM", 235), ("PETAL_DANCE", 240),
            ("DIZZY_PUNCH", 83), ("WEATHER_BALL", 167), ("SWEET_SCENT", 174),
            ("COTTON_SPORE", 200), ("ZAP_CANNON", 111), ("DRAGON_BREATH", 89), ("AEROBLAST", 216),
            ("SHEER_COLD", 187), ("GUILLOTINE", 160), ("FRENZY_PLANT", 181),
            ("HYDRO_CANNON", 173), ("HYPER_BEAM", 279), ("SMELLING_SALT", 120),
            ("ENCORE", 219), ("FLATTER", 218), ("PERISH_SONG", 258), ("MEAN_LOOK", 167),
            ("NIGHT_SHADE", 223), ("CONFUSE_RAY", 265), ("WILL_O_WISP", 210),
            ("MUD_SPORT", 232), ("LEAF_BLADE", 220), ("OVERHEAT", 226),
            ("FEATHER_DANCE", 165), ("EXTREME_SPEED", 316), ("WATER_SPOUT", 274),
            ("WATER_SPORT", 250), ("WATER_PULSE", 156), ("BULLET_SEED", 114),
            ("TWISTER", 196), ("METEOR_MASH", 213), ("MORNING_SUN", 258),
        ] {
            let mut a = MoveAnim::new(MoveAnimsDb::shared(), name, true, false, 0).unwrap();
            a.species = ["CHARMANDER".into(), "SQUIRTLE".into()];
            a.battle_terrain = i32::from(firered_data::battle::TERRAIN_BUILDING);
            a.bind_single_trainer_slots();
            for frame in 1..=end {
                let active = a.tick();
                assert_eq!(active, frame < end, "{name} frame {frame}");
                match (name, frame) {
                    ("MORNING_SUN", 7) => assert_eq!(a.live_task_counts(), (0, 0)),
                    ("MORNING_SUN", 8) => assert_eq!(a.live_task_counts(), (1, 0)),
                    ("MORNING_SUN", 33) => assert_eq!(a.morning_sun(), Some((-10, 12))),
                    ("MORNING_SUN", 73) => assert_eq!(a.morning_sun(), Some((-34, 12))),
                    ("MORNING_SUN", 113) => assert_eq!(a.morning_sun(), Some((14, 12))),
                    ("MORNING_SUN", 153) => assert_eq!(a.morning_sun(), Some((-14, 12))),
                    ("MORNING_SUN", 165) => assert_eq!(a.morning_sun(), None),
                    ("SKY_UPPERCUT", 53) => assert_eq!(a.drawn_bg_scroll_state(), ([0, 341], true)),
                    ("SKY_UPPERCUT", 80) => assert_eq!(a.drawn_bg_scroll_state(), ([-5, 638], true)),
                    ("SEISMIC_TOSS", 149) => assert_eq!(a.drawn_bg_scroll_state(), ([0, 236], true)),
                    ("SEISMIC_TOSS", 153) => assert_eq!(a.alpha_blend(), None),
                    ("PERISH_SONG", 4) => assert_eq!(a.live_task_counts(), (15, 0)),
                    ("PERISH_SONG", 5) => assert_eq!(a.live_task_counts(), (17, 0)),
                    ("FLATTER", 65) => assert_eq!(a.live_task_counts(), (19, 0)),
                    ("FLATTER", 66) => assert_eq!(a.live_task_counts(), (35, 0)),
                    ("FLATTER", 67) => assert_eq!(a.live_task_counts(), (40, 0)),
                    ("ENCORE", 28) => assert_eq!(a.hw_fade.as_ref().unwrap().coefficient(), 6),
                    ("ENCORE", 83) => assert_eq!(a.light_windows().count(), 3),
                    ("SHEER_COLD", 51) => {
                        assert_eq!(a.alpha_blend(), Some((9, 7)));
                        assert_eq!(a.sprites().iter().filter(|s| s.tag == 10010 && !s.counted).count(), 4);
                    }
                    ("CHARGE", 65) => {
                        let particles: Vec<_> = a.sprites().iter()
                            .filter(|s| s.template == "sChargingParticleSpriteTemplate").collect();
                        assert!(particles.iter().all(|s| !s.counted));
                        assert_eq!(particles.len(), 13);
                    }
                    ("MIST_BALL", 44..=45 | 169) => assert_eq!(a.live_task_counts(), (2, 0)),
                    ("MIST_BALL", 47) => assert_eq!(a.live_task_counts(), (4, 0)),
                    ("HAZE", 7) => assert_eq!(a.scrolling_fog(), Some((-4, 1, 15))),
                    ("SANDSTORM", 34) => assert_eq!(a.sandstorm().unwrap().layer(), Some((-168, -28, 7))),
                    ("CAMOUFLAGE", 98..=109) => assert_eq!(a.drawn_picture_alpha(0), 0),
                    ("CAMOUFLAGE", 110) => assert_eq!(a.drawn_picture_alpha(0), 1),
                    ("FAINT_ATTACK", 110..=139) => assert_eq!(a.drawn_picture_alpha(0), 0),
                    _ => {}
                }
            }
            assert_eq!(a.live_task_counts(), (0, 0), "{name}");
        }
    }

    #[test]
    fn ghost_curse_uses_three_nail_impacts_and_a_separate_spirit() {
        let mut a = MoveAnim::new(MoveAnimsDb::shared(), "CURSE", true, false, 0).unwrap();
        a.species = ["CHARMANDER".into(), "SQUIRTLE".into()];
        a.bind_user_types(&[firered_data::Pokedex::shared().type_id("TYPE_GHOST").unwrap()]);
        for frame in 1..=366 {
            assert_eq!(a.tick(), frame < 366, "frame {frame}");
            match frame {
                9 => assert_eq!(a.curse_window(), Some([187, 37, 202, 44])),
                22 => assert_eq!(a.curse_window(), Some([25, 5, 235, 103])),
                53 | 116 | 160 | 204 => {
                    let stage = match frame { 53 => 0, 116 => 1, 160 => 2, _ => 3 };
                    let nail = a.displayed_sprites().find(|s| s.template == "gCurseNailSpriteTemplate").unwrap();
                    assert_eq!(MoveAnim::offset(nail), (24 - stage * 8, 0));
                    assert_eq!(MoveAnim::sprite_tile_layout(nail), Some((32, 16, stage * 8)));
                }
                291 => {
                    let spirit = a.displayed_sprites().find(|s| s.template == "gCurseGhostSpriteTemplate").unwrap();
                    assert_eq!(MoveAnim::offset(spirit), (1, -2));
                    assert_eq!(a.drawn_sprite_blend(), Some((11, 5)));
                }
                _ => {}
            }
        }
        assert!(a.spawn_log.iter().all(|s| !s.default_lifetime));
        assert_eq!(a.live_task_counts(), (0, 0));
    }

    #[test]
    fn random_particles_commit_only_their_own_draws_in_both_controller_orders() {
        for (name, draws) in [
            ("WATER_SPORT", 3 * 91), ("WATER_PULSE", 12), ("BULLET_SEED", 2 * 10),
            ("TWISTER", 4), ("METEOR_MASH", 3 * 16 * 2), ("MORNING_SUN", 15),
        ] {
            for split in [false, true] {
                let mut a = MoveAnim::new(MoveAnimsDb::shared(), name, true, false, 0).unwrap();
                a.species = ["CHARMANDER".into(), "SQUIRTLE".into()];
                let mut rng = firered_data::EncounterRng::from_native_state(41);
                for _ in 0..400 {
                    if split {
                        a.native_main_callback_shared(&mut rng);
                        a.native_main_cb2_shared(&mut rng);
                    } else {
                        a.tick_shared(&mut rng);
                    }
                    if a.is_done() { break; }
                }
                assert!(a.is_done(), "{name} split {split}");
                assert_eq!(rng.calls(), draws, "{name} split {split}");
            }
        }
    }

    #[test]
    fn icy_wind_starts_at_the_attacker_edge_before_orbiting_the_target() {
        for split in [false, true] {
            let mut a = MoveAnim::new(MoveAnimsDb::shared(), "ICY_WIND", true, false, 0).unwrap();
            a.species = ["CHARMANDER".into(), "SQUIRTLE".into()];
            let mut rng = firered_data::EncounterRng::from_native_state(41);
            for frame in 1..=141 {
                if split {
                    a.native_main_callback_shared(&mut rng);
                    a.native_main_cb2_shared(&mut rng);
                } else {
                    a.tick_shared(&mut rng);
                }
                let expected = match frame {
                    45 => (-15, 136),
                    88 => (174, 50),
                    95 => (188, 75),
                    141 => (256, 10),
                    _ => continue,
                };
                let sp = &a.sprites()[0];
                assert_eq!(sp.anchor_override, Some(ANIM_ATTACKER));
                let (dx, dy) = MoveAnim::offset(sp);
                let pos = (a.anchor(ANIM_ATTACKER).coord_x() + i32::from(sp.x) + dx,
                    a.pic_offset_y_side(ANIM_ATTACKER) + i32::from(sp.y) + dy);
                assert_eq!(pos, expected, "split {split} frame {frame}");
            }
            assert_eq!(rng.calls(), 0);
        }
    }

    #[test]
    fn flamethrower_waves_match_the_lab_after_both_callback_orders() {
        // BPRE v1.0, first flame at frame 12. Check the first half-wave
        // boundary and the phases sampled by later members of the stream.
        for split in [false, true] {
            let mut a = MoveAnim::new(MoveAnimsDb::shared(), "FLAMETHROWER", true, false, 0).unwrap();
            a.species = ["CHARMANDER".into(), "SQUIRTLE".into()];
            let mut rng = firered_data::EncounterRng::from_native_state(41);
            let mut born = None;
            let mut spawns = Vec::new();
            for frame in 0..150 {
                if split {
                    a.native_main_callback_shared(&mut rng);
                    a.native_main_cb2_shared(&mut rng);
                } else {
                    a.tick_shared(&mut rng);
                }
                if let Some(sp) = a.sprites().last() {
                    let elapsed = frame - *born.get_or_insert(frame);
                    if elapsed % 4 == 0 && elapsed <= 84 {
                        assert!(!sp.default_lifetime);
                        assert_eq!(MoveAnim::sprite_image_age(sp), 1);
                        spawns.push(MoveAnim::offset(sp).1);
                    }
                    let first = &a.sprites()[0];
                    match elapsed {
                        0 => assert_eq!(MoveAnim::offset(first), (6, -1)),
                        17 => assert_eq!(MoveAnim::offset(first), (59, -35)),
                        18 => assert_eq!(MoveAnim::offset(first), (62, -37)),
                        28 => assert_eq!(MoveAnim::offset(first), (93, -71)),
                        29 => assert_eq!(a.sprites().len(), 7),
                        _ => {}
                    }
                }
                if let Some(start) = born {
                    let elapsed = frame - start;
                    if elapsed == 99 { assert_eq!(a.live_task_counts(), (5, 0)); }
                    if elapsed == 113 { assert_eq!(a.live_task_counts(), (0, 0)); }
                }
            }
            assert_eq!(spawns, [-1, 4, 8, 10, 12, 12, 11, 9, 6, 2, -3,
                                -8, -12, -16, -18, -19, -19, -18, -15, -11, -7, -3]);
            assert_eq!(rng.calls(), 0);
        }
    }

    #[test]
    fn shadow_ball_reaches_the_midpoint_waits_and_finishes_at_the_picture_origin() {
        for split in [false, true] {
            let mut a = MoveAnim::new(MoveAnimsDb::shared(), "SHADOW_BALL", true, false, 0).unwrap();
            a.species = ["CHARMANDER".into(), "SQUIRTLE".into()];
            let mut rng = firered_data::EncounterRng::from_native_state(41);
            let mut path = Vec::new();
            for _ in 0..180 {
                if split {
                    a.native_main_callback_shared(&mut rng);
                    a.native_main_cb2_shared(&mut rng);
                } else {
                    a.tick_shared(&mut rng);
                }
                if let Some(sp) = a.sprites().first() {
                    assert!(!sp.default_lifetime);
                    path.push(MoveAnim::offset(sp));
                }
                if a.is_done() { break; }
            }
            assert_eq!(path.len(), 40, "split={split}");
            assert_eq!(path[0], (3, -2));
            assert_eq!(path[4], (16, -8));
            assert_eq!(path[15..31], [(52, -23); 16]);
            assert_eq!(path[39], (104, -46));
            assert_eq!(rng.calls(), 0);
        }
    }

    #[test]
    fn pin_missile_faces_the_next_point_without_skipping_translation_steps() {
        let mut a = MoveAnim::new(MoveAnimsDb::shared(), "PIN_MISSILE", true, false, 0).unwrap();
        a.species = ["CHARMANDER".into(), "SQUIRTLE".into()];
        while a.sprites().is_empty() { assert!(a.tick()); }
        for (elapsed, expected, pa, pb) in [
            (0, (7, -14), 219, 131), (1, (11, -21), 219, 131),
            (10, (45, -58), 56, 249), (11, (49, -58), 0, 256),
            (18, (75, -47), -142, 212), (19, (75, -47), -142, 212),
        ] {
            while a.sprites()[0].age < elapsed { assert!(a.tick()); }
            let sp = &a.sprites()[0];
            assert_eq!(MoveAnim::offset(sp), expected);
            assert_eq!(MoveAnim::sprite_matrix(sp), Some((pa, pb, -pb, pa)));
        }
    }

    #[test]
    fn light_screen_keeps_the_final_sparkles_through_the_two_bg_clear_vblanks() {
        let mut a = MoveAnim::new(MoveAnimsDb::shared(), "LIGHT_SCREEN", true, true, 0).unwrap();
        a.species = ["CHARMANDER".into(), "SQUIRTLE".into()];
        while a.sprites().is_empty() { assert!(a.tick()); }
        let mut held = Vec::new();
        for elapsed in 0..=74 {
            if elapsed > 0 { assert!(a.tick()); }
            let first = a.displayed_projectiles.first();
            match elapsed {
                1 => assert_eq!(a.alpha_blend(), Some((2, 14))),
                12 => assert_eq!(a.alpha_blend(), Some((13, 3))),
                15 => assert_eq!(first.unwrap().sprite_palette_rotation, 1),
                58 => assert_eq!(a.alpha_blend(), Some((0, 16))),
                59..=61 => held.push(a.displayed_projectiles.iter().map(|s| s.age).collect::<Vec<_>>()),
                62 => assert_eq!(a.live_task_counts(), (2, 0)),
                74 => assert_eq!(a.live_task_counts(), (0, 0)),
                _ => {}
            }
        }
        assert_eq!(held.len(), 3);
        assert!(held[0].len() >= 2 && held.windows(2).all(|pair| pair[0] == pair[1]));
    }

    #[test]
    fn ice_beam_translations_affine_blink_and_sound_follow_the_lab_trace() {
        let mut a = MoveAnim::new(MoveAnimsDb::shared(), "ICE_BEAM", true, false, 0).unwrap();
        a.species = ["CHARMANDER".into(), "SQUIRTLE".into()];
        // The first loop cue and the outer crystals are born on frame 23.
        for _ in 0..40 {
            a.tick();
            if !a.sfx_log.is_empty() { break; }
        }
        let start = a.sfx_log[0].frame;
        for frame in 23..=194 {
            if frame > 23 { a.tick(); }
            assert_eq!(a.live_task_counts().1, usize::from(frame < 55));
            match frame {
                23 => assert_eq!(MoveAnim::offset(&a.sprites()[0]), (4, -2)),
                26 => {
                    let inner = a.sprites().last().unwrap();
                    assert_eq!(MoveAnim::offset(inner), (7, -4));
                    assert_eq!(MoveAnim::sprite_matrix(inner), Some((225, -120, 120, 225)));
                }
                41 => assert_eq!(a.live_task_counts(), (20, 1)),
                42 | 43 => assert_eq!(MoveAnim::offset(&a.sprites()[0]), (83, -46)),
                83 | 179 | 194 => assert_eq!(a.live_task_counts(), (0, 0)),
                106..=142 => {
                    let hit = &a.sprites()[0];
                    assert_eq!((hit.x, hit.y), (-10, -10));
                    assert_eq!(MoveAnim::sprite_hidden(hit), frame >= 124 && frame % 2 == 0);
                }
                143 => assert_eq!(a.live_task_counts(), (7, 0)),
                _ => {}
            }
        }
        let cues: Vec<_> = a.sfx_log.iter().filter(|e| e.song == 176)
            .map(|e| (e.frame - start, e.pan)).collect();
        assert_eq!(cues, [(0, -64), (10, -20), (21, 24), (32, 63)]);
    }

    #[test]
    fn loop_se_adjust_panning_reverses_for_the_opposing_attacker() {
        let d = db(r#"{"E":[["createsoundtask","SoundTask_LoopSEAdjustPanning",176,-64,63,4,4,0,10],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", false, true, 0).unwrap();
        for _ in 0..33 { a.tick(); }
        assert_eq!(a.sfx_log.iter().map(|e| e.pan).collect::<Vec<_>>(), [63, 19, -25, -63]);
        assert_eq!(a.live_task_counts().1, 0);
    }

    #[test]
    fn ice_punch_spirals_keep_the_last_sample_until_the_destroy_callback() {
        let mut a = MoveAnim::new(MoveAnimsDb::shared(), "ICE_PUNCH", true, false, 0).unwrap();
        a.species = ["CHARMANDER".into(), "SQUIRTLE".into()];
        for frame in 1..=69 {
            a.tick();
            let spirals: Vec<_> = a.sprites().iter()
                .filter(|s| matches!(s.machine, SpriteMachine::InwardSpiral { .. })).collect();
            let count = match frame { 32..=38 | 62..=68 => 4, 39..=61 => 8, _ => 0 };
            assert_eq!(spirals.len(), count, "frame {frame}");
            match frame {
                32 => {
                    assert_eq!(spirals[0].anchor_override, Some(ANIM_TARGET));
                    assert_eq!(MoveAnim::offset(spirals[0]), (12, 56));
                }
                39 => assert_eq!(MoveAnim::offset(spirals[4]), (48, 30)),
                44 => {
                    // The trace reads the uploaded OAM matrix. The live
                    // callback already has the next transform at this point.
                    let visible = a.sprites_in_band(AnimBand::InFront).into_iter()
                        .find(|sp| sp.template == "gIceCrystalSpiralInwardLarge"
                            && MoveAnim::offset(sp) == (47, -16)).unwrap();
                    assert_eq!(MoveAnim::sprite_matrix(visible), Some((236, 97, -97, 236)));
                    assert_eq!(MoveAnim::offset(spirals[4]), (41, -25));
                }
                60 | 61 => assert_eq!(MoveAnim::offset(spirals[0]), (0, 1)),
                _ => {}
            }
        }
    }

    #[test]
    fn signal_beam_recycled_pair_keeps_green_in_front_on_the_tied_frame() {
        let mut a = MoveAnim::new(MoveAnimsDb::shared(), "SIGNAL_BEAM", true, false, 0).unwrap();
        a.species = ["CHARMANDER".into(), "SQUIRTLE".into()];
        for _ in 0..61 { a.tick(); }
        let pair: Vec<_> = a.sprites_in_band(AnimBand::Between).into_iter()
            .filter(|s| MoveAnim::offset(s) == (6, -3))
            .map(|s| s.template.as_str()).collect();
        assert_eq!(pair, ["gSignalBeamRedOrbSpriteTemplate", "gSignalBeamGreenOrbSpriteTemplate"]);
    }

    #[test]
    fn blizzard_enters_from_the_edge_orbits_twice_and_holds_scroll_during_cleanup() {
        for player in [true, false] {
            let mut a = MoveAnim::new(MoveAnimsDb::shared(), "BLIZZARD", player, !player, 0).unwrap();
            a.species = ["CHARMANDER".into(), "SQUIRTLE".into()];
            for frame in 1..=308 {
                a.tick();
                if frame == 40 {
                    assert_eq!(a.bg_state(), (Some(if player { 9 } else { 10 }), 0));
                    assert_eq!(a.drawn_bg_scroll_state(), ([if player { -153 } else { 153 }, 0], true));
                }
                if !player { continue; }
                match frame {
                    42 => {
                        let first = &a.sprites()[0];
                        assert_eq!((first.x, first.y), (-91, 20));
                        assert_eq!(MoveAnim::offset(first), (4, -1));
                    }
                    84..=86 => assert_eq!(MoveAnim::offset(&a.sprites()[0]), (193, -67)),
                    90 => assert_eq!(MoveAnim::offset(&a.sprites()[0]), (213, -52)),
                    118 => assert_eq!(MoveAnim::offset(&a.sprites()[0]), (185, -66)),
                    119 => assert_eq!(MoveAnim::offset(&a.sprites()[0]), (189, -67)),
                    305..=307 => assert_eq!(a.drawn_bg_scroll_state().0[0].rem_euclid(128), 22),
                    308 => assert_eq!(a.drawn_bg_scroll_state().0[0].rem_euclid(128), 13),
                    _ => {}
                }
            }
        }
    }

    #[test]
    fn psywave_target_fade_does_not_publish_the_next_background_rotation_early() {
        let mut a = MoveAnim::new(MoveAnimsDb::shared(), "PSYWAVE", true, false, 0).unwrap();
        for _ in 0..65 { a.tick(); }
        let mut palette = a.drawn_raw_bg[2].unwrap();
        a.tick();
        assert_eq!(a.drawn_raw_bg[2], Some(palette));
        palette[1..12].rotate_right(1);
        a.tick();
        assert_eq!(a.drawn_raw_bg[2], Some(palette));
    }

    #[test]
    fn projectile_and_weather_scripts_complete_on_the_lab_frames() {
        for (name, frames) in [
            ("FLAMETHROWER", 206), ("HYDRO_PUMP", 137), ("MUD_SHOT", 141),
            ("SIGNAL_BEAM", 145), ("PSYWAVE", 203), ("ICE_BEAM", 199),
            ("ICE_PUNCH", 180), ("POWDER_SNOW", 296), ("BLIZZARD", 365),
        ] {
            let mut a = MoveAnim::new(MoveAnimsDb::shared(), name, true, false, 0).unwrap();
            a.species = ["CHARMANDER".into(), "SQUIRTLE".into()];
            while !a.is_done() && a.frame <= frames { a.tick(); }
            assert!(a.is_done(), "{name} still active");
            assert_eq!(a.frame, frames, "{name}");
            assert_eq!(a.live_task_counts(), (0, 0), "{name}");
        }
    }

    #[test]
    fn fury_cutter_counter_selects_slice_direction_and_palette_pulses() {
        for count in 1..=5 {
            for player in [true, false] {
                let mut anim = MoveAnim::new(MoveAnimsDb::shared(), "FURY_CUTTER", player, !player, 0).unwrap();
                anim.fury_cutter_count = count;
                let mut saw_slice = false;
                for _ in 0..60 {
                    if !anim.tick() { break; }
                    if let Some(sprite) = anim.sprites().iter().find(|s| s.template == "gCuttingSliceSpriteTemplate") {
                        let flipped = count & 1 != 0;
                        assert_eq!((sprite.anchor_override, sprite.flip.0), (Some(ANIM_TARGET), flipped));
                        if !saw_slice {
                            assert_eq!(i32::from(sprite.x), if flipped { -40 } else { 40 });
                            assert_eq!(anim.pic_offset_y_side(ANIM_TARGET) + i32::from(sprite.y),
                                anim.anchor(ANIM_TARGET).coord_y() - 32 + if player { 0 } else { 8 });
                            assert_eq!(MoveAnim::offset(sprite), (if flipped { 4 } else { -4 }, 4));
                        }
                        saw_slice = true;
                    }
                }
                assert!(saw_slice && anim.is_done());
                assert_eq!(anim.spawn_log.iter().any(|s| s.name == "gComplexPaletteBlendSpriteTemplate"), count > 1);
            }
        }
    }

    #[test]
    fn retail_projectile_paths_include_spawn_final_position_and_destruction() {
        // FNV-1a over (x,y,x2,y2) as little-endian s16 and the invisible byte,
        // from the live BPRE v1.0 sprite table in Oak's rival battle.
        let samples = [
            ("gCuttingSliceSpriteTemplate", "40,-32,0", 24, 0x70d527dd3481a9f6u64),
            ("gCuttingSliceSpriteTemplate", "40,-32,1", 24, 0x2671df1e65086c7d),
            ("gWebThreadSpriteTemplate", "20,0,512,20,1", 42, 0x6cf805fa6d4f6e16u64),
            ("gSwiftStarSpriteTemplate", "20,-10,20,0,22,20,1", 34, 0x8c46077a42065b1e),
            ("gSwiftStarSpriteTemplate", "20,-10,20,5,22,-18,1", 34, 0xf68a4593770d300d),
            ("gSwiftStarSpriteTemplate", "20,-10,20,-10,22,15,1", 34, 0xb1bd6ad3594cfce0),
            ("gSwiftStarSpriteTemplate", "20,-10,20,0,22,-20,1", 34, 0x994553ee767423c0),
            ("gSwiftStarSpriteTemplate", "20,-10,20,0,22,12,1", 34, 0xba18711ac4d20e5e),
            ("gRazorLeafCutterSpriteTemplate", "20,-10,20,0,22,20,1", 34, 0x8c46077a42065b1e),
            ("gRazorLeafCutterSpriteTemplate", "20,-10,20,0,22,-20,1", 34, 0x994553ee767423c0),
        ];
        for (template, args, frames, expected) in samples {
            let d = db(&format!(r#"{{"E":[["createsprite","{template}",1,3,{args}],["waitforvisualfinish"],["end"]]}}"#));
            let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
            a.species = ["CHARMANDER".into(), "SQUIRTLE".into()];
            let mut hash = 0xcbf29ce484222325_u64;
            for frame in 0..frames {
                a.tick();
                let sp = a.sprites().first().unwrap_or_else(|| panic!("{template} disappeared at {frame}"));
                let side = sp.anchor_override.unwrap_or(sp.side);
                let (dx, dy) = MoveAnim::offset(sp);
                let x = a.anchor(side).coord_x() + i32::from(sp.x);
                let y = a.pic_offset_y_side(side) + i32::from(sp.y);
                let bytes = [x, y, dx, dy].into_iter().flat_map(|n| (n as i16).to_le_bytes())
                    .chain([u8::from(MoveAnim::sprite_hidden(sp))]);
                for byte in bytes { hash = (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3); }
            }
            assert_eq!(hash, expected, "{template} {args}");
            a.tick();
            assert!(a.sprites().is_empty(), "{template} {args} survived its last callback");
        }
    }

    #[test]
    fn native_main_script_and_cb2_share_one_frame_and_new_sprites_step_in_that_cb2() {
        let d=db(r#"{"E":[["createsprite","gGreenStarSpriteTemplate",0,2,30,640],["waitforvisualfinish"],["end"]]}"#);
        let rows:Vec<serde_json::Value>=include_str!("../../../../../assets/recreation-battle-pp/native-action-followups-002/single-green-star-lifecycle/trace.jsonl")
            .lines().map(|l|serde_json::from_str(l).unwrap()).collect();
        let mut a=MoveAnim::new(&d,"TEST",true,true,0).unwrap();
        let mut rng=firered_data::EncounterRng::from_native_state(41);
        // Original state1 launches but does not invoke RunAnimScriptCommand.
        a.native_main_cb2_shared(&mut rng);
        assert_eq!((a.frame,a.sprites().len(),rng.calls()),(1,0,0));
        assert!(a.native_main_callback_shared(&mut rng));
        assert_eq!((a.frame,a.sprites().len(),rng.calls()),(2,3,1));
        let SpriteMachine::GreenStar {group,..}=&a.sprites()[0].machine else {panic!("original parent");};
        assert_eq!(group.lock().unwrap().parts[0].left,30,"CB1 runs the original initializer, not Step1");
        a.native_main_cb2_shared(&mut rng);
        assert_eq!(a.frame,2,"one CB1/CB2 pair is one frame");
        for (part,sp) in a.sprites().iter().enumerate() {
            let c=&rows[1]["sprites"][part];
            let SpriteMachine::GreenStar {group,..}=&sp.machine else {panic!("original child");};
            let state=group.lock().unwrap();let p=state.parts[part];
            assert_eq!((p.left,p.frac,p.y2),(c[4].as_i64().unwrap() as i16,c[5].as_i64().unwrap() as i16,c[3].as_i64().unwrap() as i16));
        }
    }

    #[test]
    fn native_main_and_special_callbacks_observe_their_actual_counter_phase() {
        let d=db(r#"{"E":[["createsprite","gGreenStarSpriteTemplate",0,2,30,640],["waitforvisualfinish"],["end"]]}"#);
        let mut main=MoveAnim::new(&d,"TEST",true,true,0).unwrap();
        let mut main_rng=firered_data::EncounterRng::from_native_state(41);
        main.native_main_callback_shared(&mut main_rng);
        for callback in 1..=38 {
            main.native_main_cb2_shared(&mut main_rng);
            if callback<38 {main.native_main_callback_shared(&mut main_rng);}
        }
        assert!(main.sprites().is_empty(),"original parent joins on callback38");
        assert_eq!(main.gate_view().counted_sprites,1,"the legacy shadow is still an internal visual-tail tally");
        main.native_main_callback_shared(&mut main_rng);
        assert_eq!(main.gate_view().counted_sprites,0,"next CB1 reads the real prior CB2 counter");
        main.native_main_cb2_shared(&mut main_rng);

        let mut special=MoveAnim::new(&d,"TEST",true,true,0).unwrap();
        let mut rng=firered_data::EncounterRng::from_native_state(41);
        special.native_special_cb2_shared(&mut rng); // task creates its sprites after AnimateSprites
        for _ in 1..=38 {special.native_special_cb2_shared(&mut rng);}
        assert!(special.sprites().is_empty());
        assert_eq!(special.gate_view().counted_sprites,0,"Special's task sees deaths from this CB2, without a Main-CB1 shadow");
    }

    #[test]
    fn native_split_callbacks_rejoin_random_between_script_and_visual_owners() {
        let d=db(r#"{"E":[["createsprite","gWishStarSpriteTemplate",0,40],["waitforvisualfinish"],["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,true,0).unwrap();
        let mut rng=firered_data::EncounterRng::from_native_state(1);
        a.native_main_callback_shared(&mut rng);a.native_main_cb2_shared(&mut rng);
        assert_eq!(rng.calls(),0);
        a.native_main_callback_shared(&mut rng);
        rng.next(65536); // another real owner between CB1 and CB2
        let mut expected=rng.clone();expected.next(65536);expected.next(65536);
        a.native_main_cb2_shared(&mut rng);
        assert_eq!((rng.state(),rng.calls()),(expected.state(),expected.calls()));
        assert!(a.sprites().iter().any(|s|s.template=="gMiniTwinklingStarSpriteTemplate"));
    }

    #[test]
    fn green_star_three_sprite_callbacks_match_all_original_c_lifecycle_rows() {
        let rows:Vec<serde_json::Value>=include_str!("../../../../../assets/recreation-battle-pp/native-action-followups-002/single-green-star-lifecycle/trace.jsonl")
            .lines().map(|line|serde_json::from_str(line).unwrap()).collect();
        assert_eq!(rows.len(),78);
        let d=db(r#"{"E":[["createsprite","gGreenStarSpriteTemplate",0,2,30,640],["waitforvisualfinish"],["end"]]}"#);
        for side in 0..2 {
            let mut a=MoveAnim::new(&d,"TEST",side==0,side==0,0).unwrap();
            let mut rng=firered_data::EncounterRng::from_native_state(41);
            let x=a.anchor(ANIM_ATTACKER).coord_x();let y=a.anchor(ANIM_ATTACKER).coord_y();
            a.tick_shared(&mut rng); // Original parent initializer, no Step1 yet.
            for frame in 0..=38 {
                let row=&rows[side*39+frame];
                assert_eq!(row["side"].as_u64().unwrap(),side as u64);
                assert_eq!(row["frame"].as_u64().unwrap(),frame as u64);
                assert_eq!((rng.state(),rng.calls()),(row["rng_state"].as_u64().unwrap() as u32,row["rng_calls"].as_u64().unwrap()));
                if frame==38 {assert!(a.sprites().is_empty(),"parent joins and releases all three sprites");}
                else {
                    assert_eq!(a.sprites().len(),3);
                    let parent_rank=a.sprites()[0].subpriority;
                    for (part,sp) in a.sprites().iter().enumerate() {
                        let c=&row["sprites"][part];
                        assert_eq!(c[0],1);
                        assert_eq!((sp.variant,sp.counted),(part,part==0),"child image variants start independently");
                        assert!(sp.affine.is_none(),"original gDummySpriteAffineAnimTable");
                        let slot=sp.anchor_override.unwrap_or(sp.side);
                        assert_eq!(a.anchor(slot).coord_x()+i32::from(sp.x),x+c[1].as_i64().unwrap() as i32-120);
                        assert_eq!(a.pic_offset_y_side(slot)+i32::from(sp.y),y+c[2].as_i64().unwrap() as i32-80);
                        assert_eq!(sp.subpriority,parent_rank+i32::from(part!=0));
                        assert_eq!(MoveAnim::offset(sp),(0,c[3].as_i64().unwrap() as i32),"side{side}/frame{frame}/part{part}");
                        assert_eq!(MoveAnim::sprite_hidden(sp),c[7].as_u64().unwrap()!=0);
                        let SpriteMachine::GreenStar {group,..}=&sp.machine else {panic!("native green-star owner");};
                        let state=group.lock().unwrap().clone();let p=state.parts[part];
                        assert_eq!((p.left,p.frac),(c[4].as_i64().unwrap() as i16,c[5].as_i64().unwrap() as i16));
                        if part==0 {assert_eq!(state.revealed,c[6].as_u64().unwrap() as u8);assert_eq!(state.waiting,frame>=31);}
                        else {assert_eq!(p.dummy,c[8].as_u64().unwrap()!=0);}
                    }
                }
                if frame<38 {a.tick_shared(&mut rng);}
            }
        }
    }

    fn run<'a>(anim: &mut MoveAnim<'a>, max_frames: u32) -> (u32, Vec<(u32, i32, i32)>) {
        while !anim.is_done() && anim.frame < max_frames {
            anim.tick();
        }
        let sfx = anim
            .sfx_log
            .iter()
            .map(|e| (e.frame, e.song, e.pan))
            .collect();
        (anim.frame, sfx)
    }

    #[test]
    fn refresh_retains_its_count_while_bg1_is_cleared() {
        let mut a = MoveAnim::new(MoveAnimsDb::shared(), "REFRESH", true, true, 0).unwrap();
        for frame in 1..=174 {
            a.tick();
            if (98..=100).contains(&frame) {
                assert_eq!(a.live_task_counts(), (usize::from(frame < 100), 0));
            }
            assert_eq!(a.resetting_cure_window().is_some(), frame == 100);
            assert_eq!(a.field_fade_first_line, if frame == 173 { 3 } else { 0 });
        }
    }

    #[test]
    fn barrage_alternates_steps_until_the_apex_then_flashes_on_impact() {
        let mut a = MoveAnim::new(MoveAnimsDb::shared(), "BARRAGE", true, false, 0).unwrap();
        for frame in 1..=34 {
            a.tick();
            if frame < 5 { continue; }
            let sp = a.displayed_projectiles.iter().find(|sp| matches!(sp.machine, SpriteMachine::Barrage { .. })).unwrap();
            assert!(!sp.counted);
            match frame {
                5 | 6 => assert_eq!(MoveAnim::offset(sp), (0, 0)),
                7 | 8 => assert_eq!(MoveAnim::offset(sp).0, 6),
                19 | 20 => assert_eq!(MoveAnim::offset(sp).0, 45),
                21 => assert_eq!(MoveAnim::offset(sp).0, 52),
                22 => assert_eq!(MoveAnim::offset(sp).0, 58),
                29..=34 => assert_eq!(MoveAnim::offset(sp).0, 104),
                _ => {}
            }
            assert_eq!(MoveAnim::sprite_hidden(sp), (32..=33).contains(&frame));
        }
    }

    #[test]
    fn singing_notes_alternate_palettes_and_shrink_with_signed_halfwords() {
        let mut a = MoveAnim::new(MoveAnimsDb::shared(), "SING", true, false, 0).unwrap();
        for frame in 1..=37 {
            a.tick();
            if frame < 5 { continue; }
            let sp = &a.displayed_projectiles[0];
            assert_eq!(sp.note_colors().unwrap()[4], [22975, 13290, 4095][(frame - 4) / 13]);
            if frame == 5 { assert_eq!(MoveAnim::sprite_matrix(sp), Some((234, 0, 0, 234))); }
            if frame == 35 { assert_eq!(MoveAnim::sprite_matrix(sp), Some((256, 0, 0, 256))); }
        }
    }

    #[test]
    fn razor_wind_replaces_gust_on_the_last_script_callback() {
        let mut a = MoveAnim::new(MoveAnimsDb::shared(), "RAZOR_WIND", true, false, 0).unwrap();
        let (frames, cues) = run(&mut a, 120);
        assert_eq!(frames, 45);
        assert_eq!(cues, vec![(4, 125, -64), (45, 126, -64)]);
        assert!(a.sprites.is_empty());
    }

    #[test]
    fn flail_reflects_at_shrinking_limits_and_restores_the_original_position() {
        let mut a = MoveAnim::new(MoveAnimsDb::shared(), "FLAIL", true, false, 0).unwrap();
        let mut task = battler_affine::Flail::new(0);
        let mon = &mut a.battlers[0];
        let mut matrix = None;
        for tick in 1..=42 {
            assert_eq!(task.step(mon, &mut matrix), tick != 42);
            match tick {
                1 => assert_eq!((mon.x2, mon.y2, matrix), (-8, 1, Some((255, -12, 12, 255)))),
                4 => assert_eq!((mon.x2, mon.y2), (-32, 6)),
                12 => assert_eq!((mon.x2, mon.y2), (-26, 4)),
                42 => assert_eq!((mon.x2, mon.y2, matrix), (0, 0, None)),
                _ => {}
            }
        }
    }

    #[test]
    fn spore_switches_obj_priority_while_orbiting_the_target() {
        let mut a = MoveAnim::new(MoveAnimsDb::shared(), "SPORE", true, false, 0).unwrap();
        for frame in 1..=83 {
            a.tick();
            if frame == 4 || frame == 58 {
                let sp = &a.sprites[0];
                assert!(sp.blends(false));
                assert_eq!(MoveAnim::offset(sp), if frame == 4 { (27, 1) } else { (-32, 4) });
                assert_eq!(sp.oam_priority, if frame == 4 { 2 } else { 3 });
            }
        }
        assert!(a.sprites.iter().all(|sp| sp.age < 79));
    }

    #[test]
    fn metronome_finger_switches_to_waving_once_and_shrinks_before_removal() {
        let mut a = MoveAnim::new(MoveAnimsDb::shared(), "METRONOME", true, false, 0).unwrap();
        for frame in 1..=116 {
            a.tick();
            if matches!(frame, 16 | 42 | 108 | 115) {
                let sp = a.displayed_projectiles.iter().find(|s| s.template == "gMetronomeFingerSpriteTemplate").unwrap();
                let (xx, xy, _, _) = MoveAnim::sprite_matrix(sp).unwrap();
                assert_eq!((xx, xy), match frame {
                    16 => (1424, 0), 42 => (254, -25), 108 => (289, 0), _ => (4096, 0),
                });
            }
        }
    }

    /// The roar/growl noise line drifts two-and-a-half pixels a frame and
    /// is destroyed on callback fourteen (`AnimRoarNoiseLine_Step`).
    #[test]
    fn the_roar_noise_line_drifts_and_dies() {
        let d = db(r#"{"E":[["createsprite","gRoarNoiseLineSpriteTemplate",0,2,24,-8,0],
                              ["delay",15],
                              ["createsprite","gRoarNoiseLineSpriteTemplate",0,2,24,-8,0],
                              ["waitforvisualfinish"],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut by_frame: Vec<Vec<(i32, i32)>> = Vec::new();
        for _ in 0..40 {
            a.tick();
            let alive: Vec<(i32, i32)> = a.sprites().iter().map(MoveAnim::offset).collect();
            by_frame.push(alive);
        }
        // The first step runs during creation. ROM frames 4..16 contain
        // the first three lines, and the task count drops at frame 17.
        assert_eq!(by_frame[0].len(), 1, "up at once");
        assert_eq!(by_frame[12].len(), 1, "still there on the thirteenth");
        assert_eq!(by_frame[13].len(), 0, "destroyed on the fourteenth");
        // The delay runs after it, so the second wave overlaps nothing.
        assert_eq!(by_frame[15].len(), 0);
        assert!(by_frame.iter().any(|v| v.len() == 1), "the second wave is up");
        // 0x280/256 px a frame, floored the way the ROM's `>> 8` floors.
        assert_eq!(by_frame[0][0], (2, -3));
        assert_eq!(by_frame[1][0], (5, -5));
        assert_eq!(by_frame[7][0], (20, -20));
    }

    #[test]
    fn zero_time_commands_share_one_frame() {
        // The `clearmonbg`'s own task is the one thing here that is not
        // zero-time: `end` then has to wait for it (M1023, see
        // `monbg_holds_end_until_clearmonbg_releases_it`).
        let d = db(r#"{"E":[["monbg",1],["setalpha",12,8],["blendoff"],
                     ["clearmonbg",1],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 100);
        assert_eq!(frames, 5, "CB1 sees the cleared BG after the third CB2 task run");
        assert!(sfx.is_empty());
        assert!(matches!(
            a.fx_log.last().unwrap().kind,
            FxKind::ClearMonBg(_)
        ));
    }

    /// M1023: `monbg` leaves a live task in `sMonAnimTaskIdArray[0]` and
    /// `Cmd_end` (src/battle_anim.c:470) refuses to clear `gAnimScriptActive`
    /// while it is set, so the copy's own lifetime is part of the animation:
    /// the ROM's probe measures the array clearing **three** frames after the
    /// `clearmonbg`'s frame (POUND `clearmonbg` f15 → array 0xFF f18, TACKLE
    /// f23 → f26, QUICK_ATTACK f23 → f26, WATER_GUN f119 → f122).
    #[test]
    fn monbg_holds_end_until_clearmonbg_releases_it() {
        let d = db(r#"{"E":[["monbg",1],["clearmonbg",1],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        for expect in 1..=4u32 {
            a.tick();
            assert!(
                !a.is_done(),
                "frame {expect}: the copy still holds `end` (clear run {expect})"
            );
        }
        a.tick();
        assert!(a.is_done(), "CB1 observes the released copy after Task_ClearMonBg returns");
        assert_eq!(a.frame, 5);
        // A script that never clears the copy keeps the script alive: the
        // ROM's own `Cmd_end` would sit there for good (no real move does it).
        let d2 = db(r#"{"E":[["monbg",1],["delay",1],["end"]]}"#);
        let mut b = MoveAnim::new(&d2, "TEST", true, false, 0).unwrap();
        for _ in 0..50 {
            b.tick();
        }
        assert!(!b.is_done(), "no `clearmonbg` -> `end` never passes");
    }

    /// The two gates in `Cmd_end`'s first test are *not* additive: while the
    /// `monbg` copy still holds the script, `sSoundAnimFramesToWait` is reset
    /// (src/battle_anim.c:472-475), so an SE that ran out under the copy's
    /// hold is already over when the gate lifts — the animation lasts the
    /// SE's own frames, not the copy's three plus them.
    #[test]
    fn the_monbg_gate_does_not_add_to_the_se_tail() {
        // SE_M_COMET_PUNCH (132): 25 `track_frames` + the clear frame = 26
        // (M1026's probe: TACKLE's own cue, played on f12, releases on f38).
        let d = db(r#"{"E":[["monbg",1],["playsewithpan",132,63],
                     ["clearmonbg",1],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 100);
        assert_eq!(sfx, vec![(1, 132, 63)]);
        assert_eq!(frames, 27, "27 = the SE's own 26 frames from frame 1");
        assert!(
            !a.se_playing(),
            "and the SE is over on the frame the script ends"
        );
    }

    /// M424: the blend registers and the battler invisibility are live state
    /// the renderer reads every frame, not just fx_log lines — `setalpha`
    /// puts the animation layer at eva/16 over what is underneath and
    /// `blendoff` lifts it; `invisible`/`visible` flip a battler's sprite.
    #[test]
    fn setalpha_and_invisible_track_live_state() {
        let d = db(r#"{"E":[["setalpha",12,8],["delay",2],["blendoff"],
                     ["invisible",1],["delay",2],["visible",1],["end"]]}"#);
        // target_is_player = true, so ANIM_TARGET (1) names the player's side.
        let mut a = MoveAnim::new(&d, "TEST", true, true, 0).unwrap();
        a.tick();
        assert_eq!(a.alpha_blend(), Some((12, 8)), "setalpha 12,8 -> EVA/EVB");
        assert_eq!(a.mon_hidden(), (false, false));
        let (_, _) = run(&mut a, 100);
        assert_eq!(a.alpha_blend(), None, "blendoff lifts the blend");
        assert_eq!(a.mon_hidden(), (false, false), "visible clears the hide");
    }

    /// ANIM_ATTACKER/ANIM_TARGET name the script's sides, and the battle's
    /// attacker/target mapping decides which battler that is.
    #[test]
    fn invisible_maps_the_script_side_to_the_battler() {
        // The enemy attacks the player: ANIM_ATTACKER = the enemy.
        let d = db(r#"{"E":[["invisible",0],["delay",2],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", false, true, 0).unwrap();
        a.tick();
        assert_eq!(a.mon_hidden(), (true, false), "the enemy's own sprite hides");
        // The player attacks the enemy: ANIM_ATTACKER = the player.
        let mut b = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        b.tick();
        assert_eq!(b.mon_hidden(), (false, true), "the player's own sprite hides");
    }

    /// M425: `changebg`/`fadetobg` switch the field to one of the effect
    /// backgrounds (gBattleAnimBackgroundTable) and dip the screen to black
    /// around the swap; `restorebg` puts the field's own background back.
    #[test]
    fn bg_switch_and_fade_are_live_state() {
        let d = db(r#"{"E":[["fadetobg",3],["waitbgfadeout"],["delay",2],
                     ["restorebg"],["waitbgfadein"],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.tick();
        let (bg, level) = a.bg_state();
        assert_eq!(bg, None, "out leg retains the previous field until the load");
        assert_eq!(a.bg_fade.as_ref().unwrap().target,Some(3));
        assert!(level < 16, "the fade starts dark-ish ({level})");
        for _ in 0..100 {
            if a.is_done(){break;}
            a.tick();
        }
        let (bg, level) = a.bg_state();
        assert_eq!(bg, None, "restorebg is back to the field's own background");
        assert_eq!(level, 0, "and its fade has run out");

        // changebg swaps without a fade at all.
        let d2 = db(r#"{"E":[["changebg",5],["delay",2],["end"]]}"#);
        let mut b = MoveAnim::new(&d2, "TEST", true, false, 0).unwrap();
        b.tick();
        assert_eq!(b.bg_state(), (Some(5), 0));
    }

    /// `fadetobgfromset a, b, c` picks the background by the target's side:
    /// the player's side gets `b`, the other side `a` (the contest variant
    /// uses `c`).
    #[test]
    fn fadetobgfromset_picks_by_target_side() {
        let d = db(r#"{"E":[["fadetobgfromset",1,2,3],["waitbgfadein"],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, true, 0).unwrap();
        a.tick();
        assert_eq!(a.bg_state().0,None,"out leg has not swapped yet");
        assert_eq!(a.bg_fade.as_ref().unwrap().target,Some(2));
        for _ in 0..40 {a.tick();}
        assert_eq!(a.bg_state().0, Some(2), "the player's side takes bg2");
        let mut b = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        b.tick();
        assert_eq!(b.bg_fade.as_ref().unwrap().target,Some(1));
        for _ in 0..40 {b.tick();}
        assert_eq!(b.bg_state().0, Some(1), "the other side takes bg1");
    }

    #[test]
    fn delay_n_resumes_on_frame_t_plus_n_plus_two() {
        // WaitAnimFrameCount decrements before testing and only swaps the
        // callback pointer back; the stream resumes on the next Run call:
        // delay 3 on frame T -> 3→2→1→0 across T+1..T+3, hand-back T+4,
        // execute T+5.
        let d = db(r#"{"E":[["delay",3],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 100);
        assert_eq!(sfx, vec![(6, 0, 63)], "T=1 -> SE on T+5 = frame 6");
        assert_eq!(frames, 6);
    }

    #[test]
    fn delay_zero_resumes_next_frame() {
        // delay 0 stores sAnimFramesToWait = -1, which WaitAnimFrameCount
        // treats as ready on the next frame.
        let d = db(r#"{"E":[["delay",0],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 100);
        assert_eq!(
            sfx,
            vec![(3, 0, 63)],
            "wait=-1 hands back on T+2, runs T+3"
        );
        assert_eq!(frames, 3);
    }

    #[test]
    fn loadspritegfx_blocks_the_upload_frame() {
        let d = db(r#"{"E":[["loadspritegfx",10135],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 100);
        assert_eq!(sfx, vec![(4, 0, 63)], "upload frame blocks frames 2..3");
        assert_eq!(frames, 4);
    }

    #[test]
    fn loopse_pans_first_immediately_then_every_wait_plus_one() {
        // The CB1 command plays at T. RunTasks counts once at T, so
        // the second play is at T+w and subsequent plays are w+1 apart.
        let d = db(r#"{"E":[["loopsewithpan",0,63,10,3],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 200);
        assert_eq!(sfx, vec![(1, 0, 63), (11, 0, 63), (22, 0, 63)]);
        assert_eq!(
            frames, 23,
            "CB1 observes the last CB2 sound task retirement on the following frame"
        );
    }

    #[test]
    fn waitplayse_counts_the_creation_frames_cb2() {
        let d = db(r#"{"E":[["waitplaysewithpan",0,-64,5],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 200);
        assert_eq!(sfx, vec![(6, 0, -64)]);
        assert_eq!(frames, 7, "the sound plays on frame six, and CB1 ends on the next frame");
    }

    /// M876 / `Cmd_end`'s SE tail (src/battle_anim.c:479-490): once the tasks
    /// are done the script holds for what is left of the cue that is playing,
    /// read off the rendered SE table (`assets/sfx/index.json`'s
    /// `track_frames`, the *sequence's* own length — M1026 switched this off
    /// the WAV's own `seconds`, which stops at the audible tail).  `end`
    /// re-runs the command every frame, so the animation's total is the play's
    /// frame plus the cue's pattern.
    #[test]
    fn end_waits_the_playing_se_out() {
        // playse id 136 = SE_M_JUMP_KICK: 21 track frames + 1 clear = 22.
        let d = db(r#"{"E":[["playse",136],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 200);
        assert_eq!(sfx, vec![(1, 136, 0)]);
        assert_eq!(frames, 23, "one frame of script, then the cue's 22");
        // The same cue fired *later* drains only what is left of it: `delay 9`
        // puts the play on frame 12, so the script ends 22 frames after that.
        let d = db(r#"{"E":[["delay",9],["playse",136],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, _) = run(&mut a, 200);
        assert_eq!(frames, 34, "play at 12, then its 22 frames");
    }

    /// The M1026 model itself, on the two cues the ROM probe reads off both
    /// ends of the tempo map: a 150 BPM SE walks one tick a frame
    /// (`se_m_comet_punch`: 24 ticks over f13–f37, TACKLE ends on f38 →
    /// play + 26), while a 220 BPM one packs 1.47 ticks into every frame
    /// (`se_m_vital_throw2`: 24 ticks over f11–f27, QUICK_ATTACK ends on f28 →
    /// play + 19).  Both are `assets/sfx/index.json`'s `track_frames` + the
    /// one clear frame.
    #[test]
    fn the_se_gate_follows_the_sequences_own_tempo() {
        for (id, play, release, cue) in [
            (132, 1u32, 27u32, "SE_M_COMET_PUNCH"),
            (116, 1, 20, "SE_M_VITAL_THROW2"),
        ] {
            let d = db(&format!(r#"{{"E":[["playse",{id}],["end"]]}}"#));
            let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
            let (frames, _) = run(&mut a, 200);
            assert_eq!(frames, release, "{cue}: play on {play}, release on {release}");
        }
    }

    /// The ROM's own halt: a cue longer than 90 frames holds the script for
    /// exactly 90 of them and is then stopped outright
    /// (`m4aMPlayStop(&gMPlayInfo_SE1/SE2)`).  `SE_M_EARTHQUAKE` is 3.45 s =
    /// 207 frames — the anim ends 90 frames after the script did, not 207.
    #[test]
    fn a_long_se_is_halted_after_ninety_frames() {
        let d = db(r#"{"E":[["playse",227],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, _) = run(&mut a, 400);
        assert_eq!(frames, 91, "one frame of script, then the 90-frame halt");
    }

    #[test]
    fn panse_moves_both_se_players_without_restarting_the_song() {
        use crate::sfx::SfxSource;
        let data = db(r#"{"E":[["panse",156,-64,63,2,0],["waitsound"],["end"]]}"#);
        let mut anim = MoveAnim::new(&data, "TEST", true, false, 0).unwrap();
        let mut queue = Vec::new();
        for _ in 0..400 {
            let start = anim.sfx_log.len();
            let active = anim.tick();
            anim.queue_sound_requests(start, &mut queue);
            if !active { break; }
        }
        assert!(anim.is_done());
        assert_eq!(queue[0].source, SfxSource::MoveAnim);
        assert_eq!((queue[0].id, queue[0].pan), (156, Some(-64)));
        let mut expected = (-64..=62).step_by(2).collect::<Vec<i8>>();
        expected.push(63);
        assert!(queue[1..].iter().all(|r| r.source == SfxSource::SePanpot));
        assert_eq!(queue[1..].iter().filter_map(|r| r.pan).collect::<Vec<_>>(), expected);
    }

    /// `gAnimSoundTaskCount` and `IsSEPlaying` are two different gates and the
    /// countdown only runs while the tasks are done: a task that outlives the
    /// cue's first frames makes the 90-frame halt start *later*, so the anim
    /// runs to the cue's own end instead (this is how the ROM's EARTHQUAKE
    /// gets its 207 frames — its shake tasks live ~200, docs/regression-m876).
    #[test]
    fn a_running_task_restarts_the_se_countdown() {
        // The eye sparkle lives 22 frames; the 207-frame earthquake cue runs
        // past it, so the halt's 90 start once the sprite is gone — on the
        // frame after it, which is when `end`'s gate first reads the count the
        // previous frame left (M1035).
        let d = db(
            r#"{"E":[["playse",227],["createsprite","gEyeSparkleSpriteTemplate",0,2,0,0],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, _) = run(&mut a, 400);
        assert!(
            frames > 91 && frames < 207,
            "the halt is pushed past the plain 90 (got {frames})"
        );
        assert_eq!(frames, 112, "21 frames of sprite, then the 90-frame halt");
    }

    /// `Cmd_waitsound` (src/battle_anim.c:1526-1553) watches the *sound* task
    /// count alone, then runs the same SE drain `end` does — so an SE fired
    /// just before it holds the script there too, and `stopsound` is what ends
    /// one early.
    #[test]
    fn waitsound_drains_the_se_and_stopsound_ends_it() {
        // waitsound: the cue plays on frame 1 and holds the command until its
        // 22 frames are out (so the next command runs on frame 23/24).
        let d = db(r#"{"E":[["playse",136],["waitsound"],["playse",0],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 200);
        assert_eq!(sfx.len(), 2, "both plays fired: {sfx:?}");
        assert_eq!(frames, 23, "the first cue drains, then the cue-less end");
        // stopsound: the same cue cut short by `m4aMPlayStop` does not drain.
        let d = db(r#"{"E":[["playse",136],["delay",1],["stopsound"],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, _) = run(&mut a, 200);
        assert_eq!(frames, 4, "stopsound cuts the drain as m4aMPlayStop does");
    }

    #[test]
    fn enemy_attacker_flips_panning() {
        // BattleAnimAdjustPanning: enemy attacker + player target -> pan*-1.
        let d = db(r#"{"E":[["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", false, true, 0).unwrap();
        let (_, sfx) = run(&mut a, 100);
        assert_eq!(sfx[0].2, -63);
        // Player attacker keeps the operand.
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (_, sfx) = run(&mut a, 100);
        assert_eq!(sfx[0].2, 63);
    }

    #[test]
    fn call_return_and_goto() {
        // The two markers are the same cue-less id with *different pans*:
        // M876's SE table would otherwise stretch the frame count.
        let d = db(r#"{"E":[["call","SUB"],["playsewithpan",0,63],["end"]],
                "SUB":[["playsewithpan",0,-64],["return"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (_, sfx) = run(&mut a, 100);
        assert_eq!(
            sfx,
            vec![(1, 0, -64), (1, 0, 63)],
            "same-frame call, return, continue"
        );
    }

    #[test]
    fn choosetwoturnanim_picks_by_turn_bit() {
        // The two arms carry the same cue-less id and different pans, so the
        // *pan* is what says which label the turn bit picked (M876).
        for (turn, pan) in [(0u32, 63i32), (1, -64)] {
            let d = db(r#"{"E":[["choosetwoturnanim","L","R"],["end"]],
                    "L":[["playsewithpan",0,63],["return"]],
                    "R":[["playsewithpan",0,-64],["return"]]}"#);
            let mut a = MoveAnim::new(&d, "TEST", true, false, turn).unwrap();
            let (_, sfx) = run(&mut a, 100);
            assert_eq!(sfx[0].2, pan);
        }
    }

    #[test]
    fn jumpargeq_reads_setarg() {
        let d = db(
            r#"{"E":[["setarg",7,1],["jumprettrue","T"],["playsewithpan",0,63],["end"]],
                "T":[["playsewithpan",0,63],["return"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (_, sfx) = run(&mut a, 100);
        assert_eq!(sfx, vec![(1, 0, 63)]);
    }

    /// M872 / AnimHitSplatBasic (battle_anim_normal.c:911-919): the splat's
    /// life is its *affine* animation's — `StartSpriteAffineAnim(args[3])`
    /// picks the variant at creation and `RunStoredCallbackWhenAffineAnimEnds`
    /// hands the sprite to `DestroyAnimSprite` one call after the table's
    /// `AFFINEANIMCMD_END`.
    ///
    /// `sAffineAnims_HitSplat` (:137-163) carries four variants: 0 is a single
    /// `FRAME(0,0,0,8)` (eight frames held at 1.0), 1/2/3 a duration-less
    /// `FRAME(216,216,0,0)` / `(176,…)` / `(128,…)` that *sets* the scale
    /// (0.84 / 0.69 / 0.5) ahead of the same eight-frame hold — and that extra
    /// command is one extra frame of life (the ROM's own dump has the splat on
    /// screen for eleven frames where JUMP KICK's `args[3] = 1` asks for it).
    #[test]
    fn hit_splat_lives_for_its_affine_animation() {
        // Count live gSprites entries independently of the copy already in OAM.
        // AnimateSprites advances the affine runner on the creation frame.
        for (variant, scale, life, end) in
            [(0, 0x100, 9, 11), (1, 216, 10, 12), (2, 176, 10, 12), (3, 128, 10, 12)]
        {
            let d = db(&format!(
                r#"{{"E":[["createsprite","gBasicHitSplatSpriteTemplate",0,2,0,0,1,{variant}],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}"#));
            let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
            let mut scales = Vec::new();
            let mut life_seen = 0;
            for _ in 0..20 {
                a.tick();
                if let Some(sp) = a.sprites().first() {
                    life_seen += 1;
                    scales.push(sp.affine.as_ref().expect("the splat's affine runner").x_scale);
                }
            }
            assert!(!a.spawn_log[0].default_lifetime,
                    "the audit must see a ported callback");
            assert_eq!(life_seen, life, "variant {variant} live sprite frames");
            assert_eq!(scales[0], scale, "variant {variant} sets its scale at once");
            assert!(scales.iter().all(|s| *s == scale),
                    "no growth: every frame of the variant holds that scale");
            assert_eq!(spawn_end_frame(&format!(
                r#"["createsprite","gBasicHitSplatSpriteTemplate",0,2,0,0,1,{variant}]"#)),
                end, "variant {variant} dies on the call after its END");
        }
    }

    /// AnimHitSplatBasic's own placement: `args[2]` picks the battler
    /// (`InitSpritePosToAnimAttacker`/`…Target(sprite, TRUE)` — the anchor
    /// override), `args[0]` runs through `SetAnimSpriteInitialXOffset` and
    /// `args[1]` sits on top.  `gHandleInvertHitSplatSpriteTemplate` forwards
    /// to Basic with args[1] negated for an enemy attacker
    /// (battle_anim_normal.c:937-941).
    #[test]
    fn hit_splat_anchor_offsets_and_invert() {
        let d = db(r#"{"E":[["createsprite","gBasicHitSplatSpriteTemplate",0,2,-8,4,0,1],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.tick();
        let sp = a.sprites().first().expect("up at once").clone();
        assert_eq!(sp.anchor_override, Some(ANIM_ATTACKER), "args[2] = 0");
        assert_eq!((sp.x, sp.y), (-8, 4), "args[0] (attacker left of target) and args[1]");
        assert_eq!(sp.kind, SpriteKind::HitSplat);

        // args[2] != 0 moves it onto the target.
        let d = db(r#"{"E":[["createsprite","gBasicHitSplatSpriteTemplate",0,2,0,0,1,1],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.tick();
        assert_eq!(a.sprites().first().unwrap().anchor_override, Some(ANIM_TARGET));

        // The invert template with an enemy attacker: args[1] flips.
        let d = db(r#"{"E":[["createsprite","gHandleInvertHitSplatSpriteTemplate",0,2,0,7,1,1],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", false, true, 0).unwrap();
        a.tick();
        let sp = a.sprites().first().expect("up at once").clone();
        assert_eq!((sp.x, sp.y), (0, -7), "HandleInvert negates args[1] for a foe");
        // …and leaves it alone when the player attacks.
        let mut b = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        b.tick();
        assert_eq!(b.sprites().first().unwrap().y, 7);
    }

    /// M873 / AnimHitSplatRandom (battle_anim_normal.c:944-957): the variant is
    /// `args[1]` — or `Random() & 3` when the script passes -1 — the battler
    /// comes from `args[0]` (`InitSpritePosToAnim…(sprite, FALSE)`, so the
    /// *centre* coordinates), and two `Random()` draws become the sprite's own
    /// `x2`/`y2`: `Random() % 48 - 24` ∈ [-24, 23] and `% 24 - 12` ∈ [-12, 11]
    /// (`Random()` never returns a negative, so the modulo is the plain
    /// non-negative one — `% n` on a negative would have flipped the range).
    #[test]
    fn double_pair_anchors_match_all_native_flank_centers() {
        let d=db(r#"{"E":[["end"]]}"#);
        for (player_right,player) in [(false,(32,80)),(true,(90,88))] {
            for (enemy_right,enemy) in [(false,(200,40)),(true,(152,32))] {
                for player_attacks in [false,true] {
                    let mut a=MoveAnim::new(&d,"TEST",player_attacks,!player_attacks,0).unwrap();
                    a.bind_double_pair(player_right,enemy_right);
                    let (attacker,target)=if player_attacks {(player,enemy)} else {(enemy,player)};
                    assert_eq!((a.anchor(ANIM_ATTACKER).coord_x(),a.anchor(ANIM_ATTACKER).coord_y()),attacker);
                    assert_eq!((a.anchor(ANIM_TARGET).coord_x(),a.anchor(ANIM_TARGET).coord_y()),target);
                }
            }
        }
    }
    #[test]
    fn self_target_picture_attributes_use_the_named_side_species() {
        let d=db(r#"{"E":[["end"]]}"#);
        for player in [false,true] {
            let mut a=MoveAnim::new(&d,"TEST",player,player,0).unwrap();
            a.species=["NIDORAN_F".into(),"WAILORD".into()];a.bind_double_pair(true,true);
            let slot=usize::from(!player);let (c,_)=firered_data::battle_bg::mon_coords(&a.species[slot]);
            assert_eq!(a.pic_offset_y_side(ANIM_TARGET),a.battlers[slot+2].pic_offset_y_of(&a.species[slot],player));
            assert_eq!(a.mon_pic_size_side(ANIM_TARGET),if player {(c.back_w as i32,c.back_h as i32)} else {(c.front_w as i32,c.front_h as i32)});
        }
    }

    #[test]
    fn double_four_roles_preserve_partner_identity_species_and_motion() {
        let d=db(r#"{"E":[["createvisualtask","AnimTask_ShakeMon",2,2,4,0,6,1],["waitforvisualfinish"],["end"]]}"#);
        let species=["NIDORAN_F","WAILORD","CHARIZARD","ODDISH"].map(str::to_string);
        for attacker in 0..4 { for target in 0..4 {
            let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();
            a.bind_double_participants(attacker,target,species.clone());
            for (role,id) in [(0,attacker),(1,target),(2,attacker^2),(3,target^2)] {
                assert_eq!(a.battler_slot_of(role),id);
                let (coords,_)=firered_data::battle_bg::mon_coords(&species[id]);
                assert_eq!(a.mon_pic_size_side(role),if id&1==0 {(coords.back_w as i32,coords.back_h as i32)} else {(coords.front_w as i32,coords.front_h as i32)});
                assert_eq!(a.shake_slot(ShakeKind::Mon,role),Some(id));
            }
            let mut saw_partner=false;
            for _ in 0..20 {
                a.tick();
                for id in 0..4 { if id!=attacker^2 {assert_eq!(a.shakes[id],[0,0]);} }
                saw_partner |= a.shakes[attacker^2]!=[0,0];
            }
            assert!(saw_partner);
        }}
    }

    #[test]
    fn double_palette_fade_uses_native_attacker_and_ally_target_ids() {
        let d=db(r#"{"E":[["createsprite","gSimplePaletteBlendSpriteTemplate",0,0,6,0,0,16,32767],["waitforvisualfinish"],["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,true,0).unwrap();
        a.bind_double_participants(2,0,std::array::from_fn(|_|"ODDISH".into()));
        for _ in 0..12 {a.tick();}
        let f=a.script_fade().unwrap();
        assert!(f.battler_coeff(0)>0 && f.battler_coeff(2)>0);
        assert_eq!((f.battler_coeff(1),f.battler_coeff(3)),(0,0));
    }

    #[test]
    fn double_sprite_priority_uses_actual_attacker_and_target_including_allies() {
        let d=db(r#"{"E":[["createsprite","gBasicHitSplatSpriteTemplate",1,3,0,0,1,0],["waitforvisualfinish"],["end"]]}"#);
        for attacker in 0..4 {for target in 0..4 {
            let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();
            a.bind_double_participants(attacker,target,std::array::from_fn(|_|"ODDISH".into()));a.tick();
            assert_eq!(a.sprites()[0].subpriority,[30,40,20,50][target]-3);
            assert_eq!(a.picture_subpriority(ANIM_ATTACKER),[30,40,20,50][attacker]);
        }}
        let mut self_target=MoveAnim::new(&d,"TEST",true,true,0).unwrap();self_target.tick();
        assert_eq!(self_target.sprites()[0].subpriority,PLAYER_PIC_SUBPRIORITY-3);
    }

    #[test]
    fn double_partner_slide_callback_writes_the_named_anchor_only() {
        let d=db(r#"{"E":[["createvisualtask","AnimTask_SlideOffScreen",2,3,4],["waitforvisualfinish"],["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();
        a.bind_double_participants(2,1,std::array::from_fn(|_|"ODDISH".into()));
        a.tick(); a.tick(); a.tick();
        assert!(a.battlers[3].x2>0);
        for id in 0..3 {assert_eq!(a.battlers[id].x2,0);}
        assert!(a.drawn_battler_offset(3).0>0);
    }

    #[test]
    fn double_partner_palette_selectors_leave_other_pictures_untouched() {
        let d=db(r#"{"E":[["createsprite","gSimplePaletteBlendSpriteTemplate",0,0,24,0,0,16,32767],["waitforvisualfinish"],["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();
        a.bind_double_participants(2,1,std::array::from_fn(|_|"ODDISH".into()));
        for _ in 0..12 {a.tick();}
        let f=a.script_fade().unwrap();
        assert!(f.battler_coeff(0)>0 && f.battler_coeff(3)>0);
        assert_eq!((f.battler_coeff(1),f.battler_coeff(2)),(0,0));
    }

    #[test]
    fn shared_animation_script_random_uses_current_owner_and_original_draw_order() {
        let d=db(r#"{"E":[["createsprite","gRandomPosHitSplatSpriteTemplate",0,3,0,-1],["waitforvisualfinish"],["end"]]}"#);
        for seed in [0,1,0x1234,0xffffffff] {
            let mut rng=firered_data::EncounterRng::from_native_state(seed);
            let mut expected=rng.clone();let variant=expected.next(65536)&3;
            let x=expected.next(65536) as i32%48-24;let y=expected.next(65536) as i32%24-12;
            let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();a.tick_shared(&mut rng);
            assert_eq!((rng.state(),rng.calls()),(expected.state(),3));
            let sp=a.sprites().first().unwrap();
            assert_eq!(sp.affine.as_ref().unwrap().anim_num,variant as usize);
            assert_eq!(MoveAnim::offset(sp),(x,y));
        }
    }
    #[test]
    fn shared_animation_sprite_callback_random_commits_two_starlet_draws() {
        let d=db(r#"{"E":[["createsprite","gWishStarSpriteTemplate",0,40],["waitforvisualfinish"],["end"]]}"#);
        let mut rng=firered_data::EncounterRng::from_native_state(1);
        let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();
        a.tick_shared(&mut rng);a.tick_shared(&mut rng);assert_eq!(rng.calls(),0);
        let mut expected=rng.clone();expected.next(65536);expected.next(65536);
        a.tick_shared(&mut rng);
        assert_eq!((rng.state(),rng.calls()),(expected.state(),2));
        assert!(a.sprites().iter().any(|s|s.template=="gMiniTwinklingStarSpriteTemplate"));
    }
    #[test]
    fn shared_animation_rejoins_vblanks_and_external_random_after_a_pause() {
        let d=db(r#"{"E":[["createsprite","gRandomPosHitSplatSpriteTemplate",0,3,0,-1],["delay",5],["createsprite","gRandomPosHitSplatSpriteTemplate",0,3,0,-1],["waitforvisualfinish"],["end"]]}"#);
        let mut rng=firered_data::EncounterRng::from_native_state(0x1234);
        let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();a.tick_shared(&mut rng);
        assert_eq!(rng.calls(),3);
        for _ in 0..7 {rng.next(65536);}
        let mut callbacks=0;let mut drew=false;
        for _ in 0..20 {
            rng.next(65536);callbacks+=1;
            let mut expected=rng.clone();let before=rng.calls();a.tick_shared(&mut rng);
            if rng.calls()>before {
                for _ in 0..3 {expected.next(65536);}
                assert_eq!((rng.state(),rng.calls()),(expected.state(),expected.calls()));drew=true;break;
            }
        }
        assert!(drew);assert_eq!(rng.calls(),3+7+callbacks+3);
    }

    #[test]
    fn random_pos_splat_variant_anchor_and_jitter() {
        // A script with six splats: the draws land on different values, so
        // the ranges can be checked over more than one sample.
        let spawns: Vec<String> = (0..6)
            .map(|_| r#"["createsprite","gRandomPosHitSplatSpriteTemplate",0,3,1,3]"#.to_string())
            .collect();
        let d = db(&format!(r#"{{"E":[{},["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}"#,
                            spawns.join(",")));
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut seen = Vec::new();
        for _ in 0..60 {
            a.tick();
            for sp in a.sprites() {
                let (jx, jy) = MoveAnim::offset(sp);
                assert!((-24..=23).contains(&jx), "x2 jitter {jx} out of [-24, 23]");
                assert!((-12..=11).contains(&jy), "y2 jitter {jy} out of [-12, 11]");
                seen.push((jx, jy));
            }
        }
        assert!(seen.len() >= 6, "every splat reported: {seen:?}");
        assert!(a.spawn_log.iter().all(|s| !s.default_lifetime));
        // Deterministic: the same script again draws the same jitters (the
        // port's own stream, not the ROM's — see the field's doc).
        let mut b = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut again = Vec::new();
        for _ in 0..60 {
            b.tick();
            for sp in b.sprites() {
                again.push(MoveAnim::offset(sp));
            }
        }
        assert_eq!(seen, again, "the draws replay identically");

        // `args[1] == 2` starts the third affine variant…
        let d = db(r#"{"E":[["createsprite","gRandomPosHitSplatSpriteTemplate",0,3,1,2],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.tick();
        let sp = a.sprites().first().expect("up at once").clone();
        assert_eq!(sp.affine.as_ref().unwrap().x_scale, 176, "variant 2 = 0xB0");
        assert_eq!(sp.anchor_override, Some(ANIM_TARGET), "args[0] = 1");
        assert_eq!(sp.kind, SpriteKind::HitSplat);
        // …and -1 draws it instead (`Random() & 3` is one of the four).
        let d = db(r#"{"E":[["createsprite","gRandomPosHitSplatSpriteTemplate",0,3,0,-1],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.tick();
        let sp = a.sprites().first().expect("up at once").clone();
        assert!(sp.affine.as_ref().unwrap().anim_num <= 3, "Random() & 3");
        assert_eq!(sp.anchor_override, Some(ANIM_ATTACKER), "args[0] = 0");
        // The placement is the battler's *centre* (`BATTLER_COORD_Y`, what
        // `respectMonPicOffsets = FALSE` asks for), which is not the
        // picture-offset origin the renderer hangs sprites on — and the y
        // offset is the *variant* the `-1` branch just drew (the ROM overwrites
        // `gBattleAnimArgs[1]` with it).
        let variant = sp.affine.as_ref().unwrap().anim_num as i32;
        let centre_y = a.anchor(ANIM_ATTACKER).coord_y()
            - a.pic_offset_y_side(ANIM_ATTACKER)
            + variant;
        assert_eq!(sp.y as i32, centre_y, "centre + the drawn variant");
        assert_ne!(sp.y as i32, variant, "…and the two origins really differ");
    }

    /// M873 / AnimHitSplatOnMonEdge (battle_anim_normal.c:959-969): the splat
    /// is planted on the *battler sprite's* own position — its live
    /// displacement included — with `args[1]`/`args[2]` as its x2/y2.
    #[test]
    fn mon_edge_splat_follows_the_battler() {
        // Both lunges and the splat initialize before AnimateSprites moves
        // the attacker. The splat keeps the position it sampled in CB1.
        let d = db(r#"{"E":[["createsprite","gHorizontalLungeSpriteTemplate",0,2,2,2],
                              ["createsprite","gHorizontalLungeSpriteTemplate",0,2,2,2],
                              ["createsprite","gMonEdgeHitSplatSpriteTemplate",0,2,0,5,-7,1],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        for _ in 0..4 {
            a.tick();
        }
        let sp = a
            .sprites()
            .iter()
            .find(|s| s.template == "gMonEdgeHitSplatSpriteTemplate")
            .expect("the splat is up")
            .clone();
        assert_eq!(sp.anchor_override, Some(ANIM_ATTACKER), "args[0] = 0");
        assert_eq!(sp.x, 0, "the splat sampled the initial attacker position");
        assert_ne!(a.anchor(ANIM_ATTACKER).x2, 0, "the two lunges subsequently moved the attacker");
        assert_eq!(MoveAnim::offset(&sp), (5, -7), "args[1]/args[2] are its x2/y2");
        assert_eq!(sp.affine.as_ref().unwrap().anim_num, 1, "args[3] = 1");
        assert!(!a.spawn_log.last().unwrap().default_lifetime);
    }

    /// M873 / AnimHitSplatPersistent (battle_anim_normal.c:922-933): Basic's
    /// life plus `data[0] = args[4]` counted down by
    /// `DestroyAnimSpriteAfterTimer` (battle_anim_flying.c:533-545) — the call
    /// that finds it 0 is the one that dissolves the splat, so `args[4] = 0`
    /// is exactly Basic's own last frame.
    #[test]
    fn persistent_splat_stays_up_for_args4() {
        // The birth-frame AnimateSprite consumes the first affine step.
        // Revenge keeps the final image for eight extra calls before release.
        for (timer, end) in [(0, 11), (1, 12), (8, 19)] {
            let d = db(&format!(
                r#"{{"E":[["createsprite","gPersistHitSplatSpriteTemplate",0,2,-10,-8,1,0,{timer}],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}"#));
            let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
            let (frames, sfx) = run(&mut a, 100);
            assert_eq!(sfx, vec![(end, 0, 63)], "args[4] = {timer}");
            assert_eq!(frames, end);
            assert!(!a.spawn_log[0].default_lifetime);
        }
        // The placement is Basic's (args[2]'s battler, args[0]/args[1]).
        let d = db(r#"{"E":[["createsprite","gPersistHitSplatSpriteTemplate",0,2,-10,-8,1,0,8],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.tick();
        let sp = a.sprites().first().unwrap().clone();
        assert_eq!(sp.anchor_override, Some(ANIM_TARGET), "args[2] = 1");
        assert_eq!((sp.x, sp.y), (-10, -8));
    }

    /// M873 / AnimCrossImpact (battle_anim_normal.c:971-981): the cross-impact
    /// art sits on `args[2]`'s battler like a splat (its own template has no
    /// affine table) and counts `args[3]` down in `WaitAnimForDuration` — up
    /// for exactly that many frames, then destroyed on the call that finds the
    /// counter 0.
    #[test]
    fn cross_impact_frames_and_placement() {
        let d = db(r#"{"E":[["createsprite","gCrossImpactSpriteTemplate",0,3,0,0,1,20],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut up = Vec::new();
        for _ in 0..25 {
            a.tick();
            up.push(!a.sprites().is_empty());
        }
        // `WaitAnimForDuration(data[0] = 20)` counts down from the first call
        // (the frame after the spawn), so the sprite is up on frames 1..21 and
        // dies on the call that finds the counter 0 — the same N + 2 the
        // fist/foot's own count pins.
        assert!(up[..21].iter().all(|u| *u), "up while the counter runs");
        assert!(!up[21], "gone on the call that finds it 0");
        assert!(a.sprites().is_empty());
        assert!(!a.spawn_log[0].default_lifetime, "not a fallback any more");
        assert_eq!(spawn_end_frame(
            r#"["createsprite","gCrossImpactSpriteTemplate",0,3,0,0,1,20]"#), 23);
        // args[2] picks the battler and the art is the cross impact's own.
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.tick();
        let sp = a.sprites().first().expect("up at once").clone();
        assert_eq!(sp.anchor_override, Some(ANIM_TARGET));
        assert_eq!(sp.kind, SpriteKind::HitSplat, "real art, not a mote");
        assert!(sp.affine.is_none(), "gDummySpriteAffineAnimTable");
    }

    /// M874 / AnimMovePowderParticle (battle_anim_effects_1.c:2227-2261): the
    /// particle Sleep Powder / Stun Spore / Poison Powder share.  It keeps the
    /// createsprite position plus args[0]/args[1], falls `args[3]/256` px a
    /// call (a s16 accumulator, so the shift floors a negative speed) and
    /// waves on `Sin(data[5], args[4])` with `data[5]` advancing args[5] a call.
    #[test]
    fn powder_particles_fall_wave_and_expire() {
        // amp 64 / wave 64: the wave is a quarter turn a call, so the reported
        // x2 walks 0, 64, 0, -64 …; speed 512 = 2 px a call.
        let d = db(r#"{"E":[["createsprite","gSleepPowderParticleSpriteTemplate",1,2,-30,-22,6,512,64,64],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut offsets = Vec::new();
        for _ in 0..8 {
            a.tick();
            offsets.push(a.sprites().first().map(MoveAnim::offset));
        }
        assert!(!a.spawn_log[0].default_lifetime, "not a fallback");
        // Frame 1 is the spawn, with the creation frame's own call already
        // in: x2/y2 are still 0 there (the wave is at angle 0 and the
        // accumulator at 0) and the steps follow.
        assert_eq!(offsets[0], Some((0, 0)));
        assert_eq!(
            offsets[1..6].to_vec(),
            [Some((64, 2)), Some((0, 4)), Some((-64, 6)), Some((0, 8)), Some((64, 10))],
            "the wave turns a quarter a call and y2 falls 2 px a call: {offsets:?}"
        );
        assert!(offsets[6].is_none(), "a six-frame particle is gone by frame 7");
        // The placement is the raw args[0]/args[1], on the target's origin.
        let mut b = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        b.tick();
        let sp = b.sprites().first().expect("up at once").clone();
        assert_eq!((sp.x, sp.y), (-30, -22), "the raw args[0]/args[1]");
        assert_eq!(sp.side, ANIM_TARGET, "the script flags ANIM_TARGET");
        assert_eq!(sp.kind, SpriteKind::Particle);
        // `args[2] = 6` calls in all — the creation frame's own included — and
        // then the call that finds the counter 0 destroys it: the poll behind
        // it reads the count the frame before (M1035), so the SE lands on 8.
        assert_eq!(spawn_end_frame(
            r#"["createsprite","gSleepPowderParticleSpriteTemplate",1,2,-30,-22,6,512,64,64]"#), 8);

        // A negative speed floors through the s16 shift (the ROM's `>> 8`).
        let d = db(r#"{"E":[["createsprite","gPoisonPowderParticleSpriteTemplate",1,2,0,0,4,-512,64,64],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut ys = Vec::new();
        for _ in 0..5 {
            a.tick();
            ys.push(a.sprites().first().map(|sp| MoveAnim::offset(sp).1));
        }
        assert_eq!(ys[1..4], [Some(-2), Some(-4), Some(-6)], "the s16 shift floors");

        // The amplitude is mirrored for an enemy attacker
        // (`GetBattlerSide(gBattleAnimAttacker) ? -args[4] : args[4]`).
        let d = db(r#"{"E":[["createsprite","gStunSporeParticleSpriteTemplate",1,2,0,0,4,0,64,64],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut player_wave = Vec::new();
        for _ in 0..4 {
            a.tick();
            player_wave.push(a.sprites().first().map(|sp| MoveAnim::offset(sp).0));
        }
        let mut b = MoveAnim::new(&d, "TEST", false, true, 0).unwrap();
        let mut foe_wave = Vec::new();
        for _ in 0..4 {
            b.tick();
            foe_wave.push(b.sprites().first().map(|sp| MoveAnim::offset(sp).0));
        }
        assert_eq!(player_wave, [Some(0), Some(64), Some(0), Some(-64)]);
        assert_eq!(foe_wave, [Some(0), Some(-64), Some(0), Some(64)]);
    }

    /// M874 / AnimStringWrap (battle_anim_bug.c:283-307): String Shot's string
    /// ball hangs on the *target*'s centre, blinks every third call
    /// (`invisible ^= 1` — the renderer skips a hidden sprite, the ROM keeps it
    /// in `gSprites`) and dies on its 51st call.
    #[test]
    fn string_wrap_blinks_and_expires() {
        let d = db(r#"{"E":[["createsprite","gStringWrapSpriteTemplate",1,2,6,10],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.species[0] = "CHARMANDER".into(); a.species[1] = "SQUIRTLE".into();
        // The expected placement, through the same helpers the machine uses:
        // `SetAverageBattlerPositions(target, 0, …)` is the target's *centre*,
        // and the sprite renders from its picture-offset origin.
        let expected = (
            6i16,
            (a.anchor(ANIM_TARGET).coord_y() - a.pic_offset_y_side(ANIM_TARGET) + 10) as i16,
        );
        let mut seen = Vec::new();
        for _ in 0..54 {
            a.tick();
            seen.push(
                a.sprites()
                    .first()
                    .map(|sp| (MoveAnim::sprite_hidden(sp), sp.x, sp.y, MoveAnim::offset(sp))),
            );
        }
        assert!(!a.spawn_log[0].default_lifetime, "not a fallback");
        let (_, x, y, offset) = seen[0].expect("up at once");
        assert_eq!((x, y), expected, "the target's centre + args, in render coordinates");
        assert_eq!(offset, (0, 0), "the string does not move");
        // Every third call flips `invisible`, the creation frame's own call
        // being the first: the toggles land on frames 3, 6, 9 …
        let flags: Vec<bool> = seen.iter().take(10).map(|s| s.unwrap().0).collect();
        assert_eq!(
            flags,
            [false, false, true, true, true, false, false, false, true, true]
        );
        assert!(seen[49].is_some(), "up on its 50th frame");
        assert!(seen[50].is_none(), "the 51st call destroys it");
        assert_eq!(spawn_end_frame(
            r#"["createsprite","gStringWrapSpriteTemplate",1,2,6,10]"#), 52);
    }

    /// `AnimRockTomb` / `AnimRockTomb_Step` (battle_anim_rock.c:715-744): ROCK
    /// TOMB's four rocks fall their own parabola.  `Cmd_createsprite` plants
    /// each on the target's `X_2`/`Y_PIC_OFFSET`; the init adds args[0] to `x2`
    /// and parks args[1] in `data[2]` as the parabola's base (it is *not* a y
    /// offset — the one that used to ride the sprite's placement), args[2] is
    /// the launch speed and args[3] the landed rock's hold.  Every value below
    /// is the ROM's own `gSprites` dump of the move (M1039,
    /// `/tmp/m1039/probe/rom/ROCK_TOMB.sprites.tsv`), frame for frame.
    #[test]
    fn rock_tomb_rocks_fall_on_their_own_parabola() {
        // The script's four `createsprite gRockTombRockSpriteTemplate, ANIM_TARGET, 2, …`
        // calls: (args[0], args[1], args[2], args[3]).
        let argv = [
            (20, 12, 64, 114),
            (-20, 12, 64, 98),
            (3, 6, 64, 82),
            (-3, 13, 64, 66),
        ];
        // y2 on the creation frame and the nine calls after it; the tenth step
        // clamps the accumulator at `args[1] + 11`, which the rock then holds.
        let parabola = [
            [-52, -49, -45, -40, -34, -27, -19, -10, 0, 11],
            [-52, -49, -45, -40, -34, -27, -19, -10, 0, 11],
            [-58, -55, -51, -46, -40, -33, -25, -16, -6, 5],
            [-51, -48, -44, -39, -33, -26, -18, -9, 1, 12],
        ];
        // The ROM's creation and last in-use frame per rock: the sprite lives
        // `args[3] + 9` frames (ten parabola calls plus the hold's countdown).
        let frames = [(26u32, 148u32), (46, 152), (66, 156), (86, 160)];

        let d = MoveAnimsDb::shared();
        let mut a = MoveAnim::new(d, "ROCK_TOMB", true, false, 0).unwrap();
        let mut live: Vec<Option<(u32, i32, i32, i32, Vec<i32>)>> = vec![None; 4];
        let mut done: Vec<Option<(u32, u32, Vec<i32>)>> = vec![None; 4];
        let mut ended = [false; 4];
        // The animation runs 163 frames now: the last rock dies on tick 161 and
        // the script's closing gate opens one frame later (M1035/M1036).
        while !a.is_done() && a.frame < 400 {
            a.tick();
            for sp in a.sprites() {
                if sp.template != "gRockTombRockSpriteTemplate" {
                    continue;
                }
                let i = argv
                    .iter()
                    .position(|v| v.0 == sp.x as i32)
                    .expect("the four rocks carry distinct args[0]");
                let (x, y) = (MoveAnim::offset(sp).0, MoveAnim::offset(sp).1);
                assert_eq!(x, 0, "x2 rides the sprite's own x here");
                assert_eq!((sp.x, sp.y), (argv[i].0 as i16, 0), "the raw X_2/Y_PIC_OFFSET placement");
                match &mut live[i] {
                    Some((first, _, _, _, ys)) => {
                        assert_eq!(a.frame, *first + ys.len() as u32, "no gap in the run");
                        ys.push(y);
                    }
                    None => live[i] = Some((a.frame, sp.x as i32, sp.y as i32, 0, vec![y])),
                }
            }
            for i in 0..4 {
                if let Some(entry) = &live[i] {
                    if !ended[i] && a.sprites().iter().all(|s| argv[i].0 != s.x as i32) {
                        ended[i] = true;
                        done[i] = Some((entry.0, a.frame - 1, entry.4.clone()));
                    }
                }
            }
        }
        for i in 0..4 {
            let (first, last, ys) = done[i].as_ref().expect("the rock ran its course");
            assert_eq!((*first, *last), frames[i], "rock {i}: creation/last in-use frame");
            assert_eq!(
                &ys[..10],
                &parabola[i],
                "rock {i}: the parabola's ten calls (ROM dump)"
            );
            assert!(
                ys[10..].iter().all(|v| *v == parabola[i][9]),
                "rock {i}: the landed rock holds y2 = {} for the rest of its {} calls",
                parabola[i][9],
                ys.len() - 10
            );
            assert_eq!(
                ys.len() as u32,
                argv[i].3 + 9,
                "rock {i}: `args[3] + 9` calls — ten of parabola and args[3] of hold"
            );
        }
    }

    /// The frames `gRedXSpriteTemplate` is in `gSprites` for `move_name`'s own
    /// script: `hidden` per frame from its creation frame on, the anchor its
    /// callback settled on, its `x`/`y` on that first frame, and whether the
    /// lifetime came from the declared fallback instead of its own callback.
    fn red_x_run(move_name: &str, attacker_is_player: bool) -> (Vec<bool>, i32, (i16, i16), bool) {
        let d = MoveAnimsDb::shared();
        let mut a = MoveAnim::new(d, move_name, attacker_is_player, !attacker_is_player, 0)
            .unwrap_or_else(|| panic!("{move_name} has a script"));
        let mut frames: Vec<bool> = Vec::new();
        let mut first: Option<(i32, (i16, i16), bool)> = None;
        while !a.is_done() && a.frame < 400 {
            a.tick();
            match a.sprites().iter().find(|sp| sp.template == "gRedXSpriteTemplate") {
                Some(sp) => {
                    if first.is_none() {
                        first = Some((
                            sp.anchor_override.unwrap_or(sp.side),
                            (sp.x, sp.y),
                            sp.default_lifetime,
                        ));
                    }
                    frames.push(MoveAnim::sprite_hidden(sp));
                }
                None if first.is_some() => break,
                None => {}
            }
        }
        let (anchor, xy, default_lifetime) = first.expect("the red X appears");
        (frames, anchor, xy, default_lifetime)
    }

    /// M1051 / `AnimRedX` / `AnimRedX_Step` (battle_anim_psychic.c:781-800):
    /// `gRedXSpriteTemplate` — the red X IMPRISON stamps on its user and ROCK
    /// TOMB leaves over its target — is on screen `args[1]` frames (the
    /// `args[1] + 1`th call runs the destroy), blinks `invisible` on
    /// `data[1] & 1` over the call window `data[1] > data[0] - 10`, and takes
    /// *neither* argv into its placement: args[0] only picks the anchor and
    /// args[1] is the lifetime.  The two scripts are
    /// data/battle_anim_scripts.s:3924 (IMPRISON, `…, ANIM_ATTACKER, 5,
    /// ANIM_ATTACKER, 40`) and :9312 (ROCK TOMB, `…, ANIM_TARGET, 5,
    /// ANIM_TARGET, 50`).
    ///
    /// The frame count and the blink's phase are the ROM's own, read off the
    /// `--monprobe` sprite table (`/tmp/m1051/probe/rom/*.sprites.tsv`) and off
    /// the frame-by-frame pixel diff the sweep builds from it: ROCK TOMB's X is
    /// solid through rom 163, blinks hidden/visible on rom 164/165 …, and is
    /// gone from rom 172 — 50 frames, the solid head 42 of them.
    #[test]
    fn the_red_x_lives_as_long_as_its_timer() {
        // ROCK TOMB: args[1] = 50 frames, left on the target the createsprite
        // named (args[0] = ANIM_TARGET is not 0).
        let (rock, rock_anchor, rock_xy, rock_default) = red_x_run("ROCK_TOMB", true);
        assert_eq!(rock.len(), 50, "args[1] = 50 frames; the 51st call destroys it");
        assert_eq!(rock_anchor, ANIM_TARGET, "left on the createsprite placement");
        assert_eq!(rock_xy, (0, 0), "neither argv is an offset");
        assert!(!rock_default, "its own callback, not the 25-frame fallback");
        // `data[1] > 50 - 10` is false through the call with data[1] = 40 (the
        // sprite's 41st frame), so the blink covers the nine calls still up
        // after it, `invisible = data[1] & 1`: the odd calls vanish.
        assert!(rock[..41].iter().all(|h| !h), "solid until data[1] = 40");
        assert_eq!(
            rock[41..],
            [true, false, true, false, true, false, true, false, true],
            "then every odd call from data[1] = 41 on"
        );
        // IMPRISON: its 40 callbacks span 42 display frames. Task_ClearMonBg
        // holds data[1] at 2 during ROM frames 132 and 133.
        let (imp, imp_anchor, imp_xy, imp_default) = red_x_run("IMPRISON", true);
        assert_eq!(imp.len(), 42, "40 callbacks and two held VBlanks");
        assert_eq!(imp_anchor, ANIM_ATTACKER, "args[0] = 0 re-places it on the user");
        assert_eq!(imp_xy, (0, 0), "neither argv is an offset");
        assert!(!imp_default, "its own callback, not the fallback");
        assert!(imp[..33].iter().all(|h| !h), "solid until data[1] = 30");
        assert_eq!(
            imp[33..],
            [true, false, true, false, true, false, true, false, true],
            "the same window, shifted by the shorter timer"
        );
        // A foe attacker gets its own anchor without the script changing.
        let (foe_imp, foe_anchor, _, _) = red_x_run("IMPRISON", false);
        assert_eq!(foe_anchor, ANIM_ATTACKER, "the attacker's own X_2/Y_PIC_OFFSET");
        assert_eq!(foe_imp.len(), 42, "clearing the BG also holds the foe's timer");
    }

    /// M1035 step 0 (temporary): the port's own per-frame script timeline for
    /// one move, printed as the same columns the ROM's `endgates` probe
    /// writes (`sBattleAnimScriptPtr` / `sAnimFramesToWait` /
    /// `gAnimScriptCallback` / `gAnimVisualTaskCount`), so the two tables can
    /// be diffed line by line.
    ///
    /// Run with
    /// `cargo test -p firered-app --lib m1035_trace -- --ignored --nocapture`.
    #[ignore = "M1035 diagnostic: prints a 240-frame timeline; run it with --ignored"]
    #[test]
    fn m1035_trace() {
        let name = std::env::var("M1035_MOVE").unwrap_or_else(|_| "ROCK_TOMB".into());
        for mv in name.split(',') {
            let d = MoveAnimsDb::shared();
            let mut a = MoveAnim::new(d, mv, true, false, 0).unwrap();
            println!("== {mv}");
            println!("frame\tpc\top\twait\tcb\ttasks\tsprites\tcounted\tsum");
            for _ in 0..240 {
                if a.is_done() {
                    break;
                }
                let before = a.spawn_log.len();
                a.tick();
                let op = a.entry.get(a.pc).map(|c| c.op()).unwrap_or("END");
                let counted = a.sprites.iter().filter(|s| s.counted).count();
                let spawned: Vec<String> = a.spawn_log[before..]
                    .iter()
                    .map(|s| format!("{}:{}", s.kind, s.name))
                    .collect();
                let live: Vec<String> = a
                    .sprites
                    .iter()
                    .map(|s| {
                        let (dx, dy) = MoveAnim::offset(s);
                        format!("{}@{}({},{})d({},{})", s.template, s.age, s.x, s.y, dx, dy)
                    })
                    .collect();
                println!(
                    "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\tspawn={}",
                    a.frame,
                    a.pc,
                    op,
                    a.wait,
                    match a.callback {
                        Callback::Run => "Run",
                        Callback::WaitFrames => "WAIT",
                    },
                    a.visual_tasks.len(),
                    a.sprites.len(),
                    counted,
                    a.visual_tasks.len() + counted,
                    spawned.join("+"),
                );
                if !live.is_empty() {
                    println!("    live {}", live.join(" "));
                }
            }
            println!("== {mv} done at frame {}", a.frame);
        }
    }

    #[test]
    fn waitforvisualfinish_polls_until_tasks_clear() {
        // The launch callback and this frame's AnimateSprites both run.
        let d = db(
            r#"{"E":[["createsprite","gBasicHitSplatSpriteTemplate",0,2,0,0],["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 100);
        assert_eq!(sfx, vec![(11, 0, 63)], "CB2 retires the splat at 10; the next CB1 releases the script");
        assert_eq!(frames, 11);
    }

    /// M877 / `AnimTask_HorizontalShake` (battle_anim_ground.c:555-640): the
    /// terrain mode writes `gBattle_BG3_X` every second frame for `args[2]`
    /// writes, then in 4-write phases with the amplitude dropping one a phase,
    /// and puts the scroll back on the frame it destroys itself.
    #[test]
    fn horizontal_shake_scrolls_the_terrain_and_puts_it_back() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_HorizontalShake",5,5,10,50],
                      ["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut xs = Vec::new();
        let mut cpu = Vec::new();
        for _ in 0..6 {
            a.tick();
            xs.push(a.terrain_x());
            cpu.push(a.cpu_terrain_x());
        }
        // The original writes gBattle_BG3_X in RunTasks. Its VBlank copy is
        // visible one refresh later; OAM battler positions take one more.
        assert_eq!(cpu, vec![0, 13, 13, -13, -13, 13]);
        assert_eq!(xs, vec![0, 0, 13, 13, -13, -13]);
        let (frames, _) = run(&mut a, 400);
        assert_eq!(frames, 100 + 96 + 1 + 1);
        assert_eq!(a.terrain_x(), 0, "and the scroll is back where it started");
    }

    /// The battler modes: `MAX_BATTLERS_COUNT` (4) writes *both* battlers'
    /// `x2` at half the amplitude (`(offset / 2) + (offset & 1)` on the even
    /// writes, the negated half on the odd ones), a 0-3 argument only its own
    /// side, and the partner ids 2/3 destroy the task on the spot
    /// (`GetAnimBattlerSpriteId` finds no sprite for them).
    #[test]
    fn horizontal_shake_moves_battlers_by_half_the_amplitude() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_HorizontalShake",5,4,2,16],
                      ["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        for _ in 0..3 {
            a.tick();
        }
        // args[1] = 2 -> a 5-px amplitude: 3 px on the even write.
        let (edx, _, pdx, _) = a.mon_sprite_offsets();
        assert_eq!((edx, pdx), (3, 3), "all visible battlers take the write");
        // M881: the screen trails the write by one frame (`x2` is baked into
        // the OAM buffer the next VBlank), which is what the renderer reads.
        assert_eq!(a.drawn_mon_sprite_offsets(), (0, 0, 0, 0), "not up yet");
        a.tick();
        let (edx, _, pdx, _) = a.drawn_mon_sprite_offsets();
        assert_eq!((edx, pdx), (3, 3), "up on the next frame");
        a.tick();
        let (edx, _, pdx, _) = a.mon_sprite_offsets();
        assert_eq!((edx, pdx), (-2, -2), "and the negated half on the odd one");
        assert_eq!(
            a.drawn_mon_sprite_offsets(),
            (3, 0, 3, 0),
            "which the screen has not taken yet"
        );
        a.tick();
        assert_eq!(a.drawn_mon_sprite_offsets(), (-2, 0, -2, 0), "one frame on");

        // A single battler argument moves just that side; `ANIM_TARGET` is the
        // foe's sprite here.
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_HorizontalShake",5,1,2,16],
                      ["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        for _ in 0..3 {
            a.tick();
        }
        let (edx, _, pdx, _) = a.mon_sprite_offsets();
        assert_eq!((edx, pdx), (3, 0), "only the target's sprite shakes");

        // The partner ids: no sprite to find, so nothing is created at all.
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_HorizontalShake",5,2,2,16],
                      ["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, _) = run(&mut a, 100);
        assert_eq!(frames, 1, "the task is destroyed the frame it is made");
        assert_eq!(a.mon_sprite_offsets().0, 0);
    }

    /// M892 / MAGNITUDE：`AnimTask_IsPowerOver99`（battle_anim_ground.c:713-717）
    /// 只做一件事 —— 把 `gBattleAnimArgs[15] = gAnimMovePower > 99` 写进去，
    /// **同一个回调里自毁**，所以紧跟着的 `waitforvisualfinish` 隔一帧就过
    /// （M882 量过：没建模时它多等 ~24 帧，摇晃从"自己的第 28 帧"才起，真机
    /// 是激活后第 3 帧）。它写的是 **args[15]**，不是 `jumprettrue` 家族的
    /// `ARG_RET_ID`（7），所以脚本用 `jumpargeq 15, …` 读它。
    #[test]
    fn is_power_over99_is_a_one_frame_query() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_IsPowerOver99",2],
                      ["waitforvisualfinish"],
                      ["jumpargeq",15,1,"Intense"],
                      ["jumpargeq",15,0,"Regular"],
                      ["end"]],
                "Intense":[["playsewithpan",1,63],["end"]],
                "Regular":[["playsewithpan",2,63],["end"]]}"#,
        );
        // > 99 → MagnitudeIntense
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.move_power = 150;
        let (_, sfx) = run(&mut a, 100);
        assert_eq!(sfx, vec![(1, 1, 63)], "power 150 takes the intense branch");
        assert_eq!(a.args[15], 1, "…which is what args[15] says");
        // The query never becomes a visual task, so `waitforvisualfinish` has
        // nothing to wait for (`run` 的帧数到这里是那个 SE 自己的尾巴，不是它)。
        assert!(a.visual_tasks.is_empty(), "the query leaves no task behind");
        // ≤ 99 → MagnitudeRegular
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.move_power = 90;
        let (_, sfx) = run(&mut a, 100);
        assert_eq!(sfx, vec![(1, 2, 63)], "power 90 takes the regular branch");
        assert_eq!(a.args[15], 0);
    }

    /// M892：真机那一帧的摇晃 —— MAGNITUDE 的脚本传 `args[1] = 0`，所以振幅
    /// 是 `gAnimMovePower / 10 + 3`；那一场抽到 magnitude 8（威力 90）⇒ 12。
    #[test]
    fn magnitude_shakes_by_the_dynamic_power() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_IsPowerOver99",2],
                      ["waitforvisualfinish"],
                      ["jumpargeq",15,1,"Intense"],
                      ["goto","Regular"]],
                "Regular":[["createvisualtask","AnimTask_HorizontalShake",5,5,0,50],
                           ["waitforvisualfinish"],["end"]],
                "Intense":[["createvisualtask","AnimTask_HorizontalShake",5,5,0,50],
                           ["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.move_power = 90; // gBattleMovePower = gDynamicBasePower (magnitude 8)
        let mut frames = 0;
        while a.terrain_x() == 0 && frames < 60 {
            a.tick();
            frames += 1;
        }
        assert!(frames <= 5, "the shake starts right away, not after a stint: {frames}");
        assert_eq!(a.terrain_x(), 12, "90 / 10 + 3");
    }

    /// The amplitude's two sources (battle_anim_ground.c:560-563): a nonzero
    /// `args[1]` is `args[1] + 3` pixels, a zero one is `gAnimMovePower / 10 +
    /// 3` — the port's `move_power`, which the battle fills in from the move's
    /// table entry (Magnitude is the script that passes 0).
    #[test]
    fn horizontal_shake_falls_back_to_the_move_power() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_HorizontalShake",5,5,0,50],
                      ["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.move_power = 100; // Earthquake's own power
        for _ in 0..3 {
            a.tick();
        }
        assert_eq!(a.terrain_x(), 13, "100 / 10 + 3");
        // The same script without a power shakes by the floor of 3.
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        for _ in 0..3 {
            a.tick();
        }
        assert_eq!(a.terrain_x(), 3, "0 / 10 + 3");
    }

    #[test]
    fn simple_palette_blend_lives_while_fade_active() {
        // AnimSimplePaletteBlend (delay 0, blend 0 -> 8): the fade singleton
        // clears after 2*(8/2)+7 = 15 updates; the binding sprite dies on
        // its first step afterwards.
        let d = db(
            r#"{"E":[["createsprite","gSimplePaletteBlendSpriteTemplate",0,0,0,0,0,8,0],["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 100);
        // The sprite dies with the fade on its fifteenth frame; the poll's own
        // frame reads the count the frame before (M1035), so the SE lands on 16.
        assert_eq!(sfx[0].0, 16, "fade 0→8 clears after 15 updates, the SE at 16");
        assert_eq!(frames, 16);
    }

    /// M875 / `UnpackSelectedBattlePalettes` (battle_anim_normal.c:320-330):
    /// the selector's bits name BG palettes 1-3, each battler's *own* OBJ
    /// palette (16 + the battler's id) and the two anim background plates'
    /// BG palettes 8/9.  The two partner bits select nothing at all: what
    /// they ask is `IsBattlerSpriteVisible(partner)` about a partner a single
    /// battle does not have.
    #[test]
    fn unpack_selected_palettes_is_the_decomps_bitfield() {
        assert_eq!(unpack_selected_palettes(F_PAL_BG, 0, 1), 0xE, "palettes 1-3");
        // The battler bits follow the *script's* attacker/target, not a fixed
        // side: the same selector names a different OBJ palette when the foe
        // is the one attacking.
        assert_eq!(unpack_selected_palettes(F_PAL_ATTACKER, 0, 1), 1 << 16);
        assert_eq!(unpack_selected_palettes(F_PAL_ATTACKER, 1, 0), 1 << 17);
        assert_eq!(unpack_selected_palettes(F_PAL_TARGET, 0, 1), 1 << 17);
        assert_eq!(unpack_selected_palettes(F_PAL_TARGET, 1, 0), 1 << 16);
        assert_eq!(unpack_selected_palettes(F_PAL_ANIM_1, 0, 1), 1 << 8);
        assert_eq!(unpack_selected_palettes(F_PAL_ANIM_2, 0, 1), 1 << 9);
        assert_eq!(
            unpack_selected_palettes(F_PAL_ATK_PARTNER | F_PAL_DEF_PARTNER, 0, 1),
            0,
            "a single battle has no partner to show"
        );
        assert_eq!(
            unpack_selected_palettes(
                F_PAL_BG | F_PAL_ATTACKER | F_PAL_TARGET | F_PAL_ANIM_1 | F_PAL_ANIM_2,
                0,
                1
            ),
            0xE | (1 << 16) | (1 << 17) | (1 << 8) | (1 << 9)
        );
    }

    /// M875: what a script's fade does once it is up.  The selector decides
    /// *which* layers move (String Shot's `F_PAL_BG` alone leaves the mon
    /// pictures and every object alone), and the coefficient that lands
    /// *stays* — the ROM's `gPlttBufferFaded` is not restored when the walk
    /// ends, it is what the field carries until the script's next
    /// `BeginNormalPaletteFade` blends it back.
    #[test]
    fn double_palette_masks_follow_roles_and_both_partners() {
        let d = db(r#"{"E":[["delay",60],["end"]]}"#);
        for attacker in 0..4 {
            for target in 0..4 {
                for (selector, selected) in [(F_PAL_ATTACKER, attacker),
                    (F_PAL_TARGET, target), (F_PAL_ATK_PARTNER, attacker ^ 2),
                    (F_PAL_DEF_PARTNER, target ^ 2)] {
                    let mut a = MoveAnim::new(&d,"TEST",true,false,0).unwrap();
                    a.configure_doubles(attacker,target,std::array::from_fn(|_|"PIKACHU".into())).unwrap();
                    a.palette_fade = Some(ScriptFade::begin(selector|F_PAL_BG|F_PAL_ANIM_1,
                        0,16,16,31,true,attacker as u8,target as u8,true));
                    let raw = a.palette_fade.unwrap().mask;
                    let fade = a.script_fade().unwrap();
                    assert_eq!(fade.mask, (1 << (16 + selected)) | 0xE | (1 << BG_ANIM_PAL_1));
                    assert_eq!(a.palette_fade.unwrap().mask,raw,"reading must not mutate fade timing/state");
                }
            }
        }
    }

    #[test]
    fn a_script_fade_names_its_layers_and_keeps_its_coefficient() {
        // F_PAL_TARGET with the player attacking: the foe's own OBJ palette.
        let d = db(
            r#"{"E":[["createsprite","gSimplePaletteBlendSpriteTemplate",0,5,4,2,0,16,0],["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut most = 0;
        let mut frames = 0;
        while !a.is_done() && frames < 200 {
            a.tick();
            frames += 1;
            let Some(f) = a.script_fade() else { continue };
            assert_eq!(f.field_coeff(), 0, "F_PAL_TARGET does not name BG 1-3");
            assert_eq!(f.plates_coeff(), 0, "nor the anim plates");
            assert_eq!(f.battler_coeff(0), 0, "nor the player's own palette");
            assert_eq!(f.target5(), [0, 0, 0], "RGB_BLACK is the scripts' 0");
            most = most.max(f.battler_coeff(1));
        }
        assert_eq!(most, 16, "the foe's picture takes the whole blend");
        // The script is held by the fade-binding sprite until the walk lands,
        // and the sprite's death does not take the coefficient with it: the
        // battle reads the *last* pass off the singleton afterwards.
        let f = a.script_fade().expect("the singleton outlives its sprite");
        assert!(!f.active());
        assert_eq!(f.battler_coeff(1), 16, "the blend stays where it landed");
        assert!(a.is_done());
    }

    /// M875: the script fade's own cadence, which is the ROM's own String
    /// Shot frames (docs/regression-m875: a `M857_SHOT` per-frame dump shows
    /// the field at 2, 4, 6, 8 and 9 exactly four frames apart).  The walk
    /// takes its first call from `BeginNormalPaletteFade` itself, the BG
    /// bank steps a unit every fourth call with delay 2, and the OBJ bank
    /// trails the BG one step behind (`PaletteFade::obj_coeff`).
    #[test]
    fn a_script_fade_steps_its_bg_bank_every_fourth_call() {
        // delay 2, 0 → 9, RGB_BLACK, F_PAL_BG | F_PAL_TARGET (so both banks
        // are readable at once).
        let d = db(
            r#"{"E":[["createsprite","gSimplePaletteBlendSpriteTemplate",0,5,5,2,0,9,0],["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut series: Vec<(u32, u8, u8)> = Vec::new();
        while !a.is_done() && a.frame < 200 {
            a.tick();
            if let Some(f) = a.script_fade() {
                // The fade's walk is writer metadata; displayed palettes are
                // the transferred shared buffer, including the birth upload.
                series.push((a.frame,
                    a.drawn_bg_palette_blend[1].map_or(0,|p|p.0),
                    a.drawn_mon_palette_blend[1].map_or(0,|p|p.0)));
            }
        }
        // Every coefficient change of the BG bank, relative to the first one.
        let mut changes: Vec<(u32, u8)> = Vec::new();
        let mut last = None;
        for (frame, bg, _) in &series {
            if Some(*bg) != last {
                changes.push((*frame, *bg));
                last = Some(*bg);
            }
        }
        let start = changes[0].0;
        let spread: Vec<(u32, u8)> = changes
            .iter()
            .map(|(frame, coeff)| (frame - start, *coeff))
            .collect();
        assert_eq!(
            spread,
            vec![(0, 0), (4, 2), (8, 4), (12, 6), (16, 8), (20, 9)],
            "the BG bank steps two units every fourth call and lands on 9"
        );
        // The OBJ bank never leads the BG one and never trails by more than
        // one step (the same relationship M862's own tests pin).
        assert!(
            series.iter().any(|(_, bg, obj)| bg > obj),
            "the two banks are one step apart in between"
        );
        for (_, bg, obj) in &series {
            assert!(bg >= obj, "the OBJ bank never leads: {series:?}");
            assert!(bg - obj <= 2, "and never trails by more than a step");
        }
    }

    #[test]
    fn bg_fade_does_not_block_visual_finish_but_blocks_waitbg() {
        // Task_FadeToBg is outside gAnimVisualTaskCount: waitforvisualfinish
        // passes immediately; waitbgfadeout holds until the out-leg (T+18).
        let d = db(
            r#"{"E":[["fadetobg",3],["waitforvisualfinish"],["playsewithpan",0,63],["waitbgfadeout"],["playsewithpan",0,63],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 200);
        assert_eq!(sfx[0].0, 1, "fadetobg does not block waitforvisualfinish");
        assert_eq!(sfx[1].0, 20, "waitbgfadeout passes when state hits 2 (T+19)");
        assert_eq!(frames, 20);
    }

    #[test]
    fn lunge_sprite_lives_two_legs() {
        // Two eight-step legs. Each finishes by installing its next callback.
        let d = db(
            r#"{"E":[["createsprite","gHorizontalLungeSpriteTemplate",0,0,8,2,0],["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 200);
        assert_eq!(sfx[0].0, 21, "two legs, callback swaps, destruction and the CB1 poll");
        assert_eq!(frames, 21);
    }

    #[test]
    fn fist_foot_counts_args2() {
        // AnimBasicFistOrFoot: WaitAnimForDuration(data[0]=args[2]=10) ->
        // destroyed on the step finding the counter 0 (T+11), the poll's own
        // frame a frame behind it (M1035).
        let d = db(
            r#"{"E":[["createsprite","gFistFootSpriteTemplate",0,2,0,0,10,1,0],["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 200);
        assert_eq!(sfx[0].0, 13);
        assert_eq!(frames, 13);
    }

    #[test]
    fn blend_battle_anim_pal_is_args_driven() {
        // delay args[1]=0, start args[2]=0, target args[3]=4: destroyed on
        // the fourth CB2 writes 4 and retires it. CB1 resumes on frame five.
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_BlendBattleAnimPal",2,1,0,0,4,0],["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 200);
        assert_eq!(sfx[0].0, 5);
        assert_eq!(frames, 5);
    }

    #[test]
    fn instant_tasks_never_block() {
        // SetPsychicBackground decrements gAnimVisualTaskCount in its init.
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_SetPsychicBackground",2],["playsewithpan",0,63],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 100);
        assert_eq!(sfx, vec![(1, 0, 63)], "the task is gone the same frame");
        assert_eq!(frames, 1);
    }

    #[test]
    fn pound_full_script_matches_hand_math() {
        // POUND = loadspritegfx(frame 1) -> zero-time block on frame 3:
        // SE_M_DOUBLE_SLAP(127) @ 3, pan SOUND_PAN_TARGET(63), hit splat +
        // ShakeMon(target,3,0,6,1).  The ShakeMon outlives the splat
        // (lifetime 1+6*2=13), so `end`'s gates first clear on frame 15.
        let d = firered_data::move_anims::MoveAnimsDb::shared();
        let mut a = MoveAnim::new(d, "POUND", true, false, 0).unwrap();
        // Mid-run: the zero-time block (SE, splat, ShakeMon) lands on
        // frame 4 (upload frame 1, Wait hand-back 2, idle 3, run 4).
        a.tick();
        a.tick();
        a.tick();
        a.tick();
        assert_eq!(
            a.sfx_log,
            vec![SfxEvent {
                frame: 4,
                song: 127,
                pan: 63
            }]
        );
        assert!(a.sprites.iter().any(|s| s.kind == SpriteKind::HitSplat));
        let mut guard = 0;
        while !a.is_done() && guard < 300 {
            a.tick();
            guard += 1;
        }
        // The half wave runs its six mirrors from frame 4 and dies on frame
        // 14 (M1017: two body calls on the creation frame, then one a frame),
        // so it is the hit splat that holds `end` open to frame 15 — and
        // `clearmonbg`'s own copy three frames longer (M1023: the ROM's probe
        // clears `sMonAnimTaskIdArray[0]` on f18 with the command on f15).
        // Past both, SE_M_DOUBLE_SLAP's own pattern holds it to frame 30
        // (M1026: play on f4 + 26 = the ROM's own 30-frame POUND).
        let last_shake = a
            .fx_log
            .iter()
            .filter_map(|e| match e.kind {
                FxKind::ShakeMon { .. } => Some(e.frame),
                _ => None,
            })
            .next_back();
        assert_eq!(last_shake, Some(13), "the task's last live frame");
        assert_eq!(a.frame, 30);
    }

    /// `AnimTask_ShakeMon`'s half wave, frame for frame: M1017's `monsprites`
    /// probe read POUND's own `x2` off the ROM (`3 3 0 0 3 3 0 0`, with the
    /// task created on the frame the mon's `monbg` copy appears, and the task
    /// dead two frames after the last write).  The creation frame carries
    /// *two* body calls — the init's own `func(taskId)` and the frame's
    /// `RunTasks` pass — so the opening `+amp` is already back to 0 by the end
    /// of that frame.
    ///
    /// Two series are pinned below: what the task *writes*
    /// (`live_mon_shake`, the number the ROM's own `gSprites[]` dump carries)
    /// and what the frame *draws* (`mon_shake`, one frame later — the OAM
    /// buffer's own lag, which is why the ROM's screenshots carry the shift
    /// one frame after the write).
    #[test]
    fn shake_mon_half_wave_matches_the_rom() {
        // (target, amp_x=3, amp_y=0, repeats=6, interval=1)
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_ShakeMon",2,1,3,0,6,1],["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (mut written, mut drawn) = (Vec::new(), Vec::new());
        let mut guard = 0;
        while !a.is_done() && guard < 300 {
            a.tick();
            written.push(a.live_mon_shake().0);
            drawn.push(a.mon_shake().0);
            guard += 1;
        }
        // created on frame 1: the write at 1 is clobbered in the same frame,
        // then amp on 3,4 and 7,8, and the task dies on 11 writing 0 — the
        // twelfth entry is the script's own poll frame, which only sees the
        // death on the next frame (M1035) and writes nothing.
        assert_eq!(written, vec![0, 0, 3, 3, 0, 0, 3, 3, 0, 0, 0, 0]);
        assert_eq!(drawn, vec![0, 3, 0, 0, 3, 3, 0, 0, 3, 3, 0, 0], "VBlank uploads the OAM built between the initializer and RunTasks");
        assert_eq!(a.frame, 12, "the task's own life + the script's own poll frame");

        // ShakeMon2 is the *full* square wave: +amp then -amp, never 0.  The
        // ROM reads (POISON STING, amp 2, repeats 5) -2 -2 +2 +2 -2 -2 +2 +2
        // and clears on the frame its last write destroys the task.
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_ShakeMon2",2,1,2,0,5,1],["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (mut written, mut drawn) = (Vec::new(), Vec::new());
        let mut guard = 0;
        while !a.is_done() && guard < 300 {
            a.tick();
            written.push(a.live_mon_shake().0);
            drawn.push(a.mon_shake().0);
            guard += 1;
        }
        assert_eq!(written, vec![-2, -2, 2, 2, -2, -2, 2, 2, 0, 0]);
        assert_eq!(drawn, vec![0, 2, -2, -2, 2, 2, -2, -2, 2, 2], "VBlank uploads the OAM built between the initializer and RunTasks");
    }

    /// M1021: the same field's **vertical** half, frame for frame.  The tasks
    /// write `y2` beside `x2` with the same arithmetic, so an `amp_y`-only
    /// `ShakeMon` — ABSORB, HYDRO PUMP and DRAGON CLAW all pass `amp_x = 0`
    /// with a non-zero `amp_y` (e.g. `AnimTask_ShakeMon, 5, ANIM_TARGET, 0, 5,
    /// 5, 1`, data/battle_anim_scripts.s:5820) — walks the x series above on
    /// the other axis, and the screen takes it one frame late exactly like x.
    /// That pair of series is what `battle.rs`'s draw reads for both axes.
    #[test]
    fn shake_mon_amp_y_uses_the_same_buffered_oam_as_x() {
        // (target, amp_x=0, amp_y=3, repeats=6, interval=1)
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_ShakeMon",5,1,0,3,6,1],["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (mut written, mut drawn, mut xs) = (Vec::new(), Vec::new(), Vec::new());
        let mut guard = 0;
        while !a.is_done() && guard < 300 {
            a.tick();
            written.push(a.live_mon_shake().1);
            drawn.push(a.mon_shake().1);
            xs.push(a.live_mon_shake().0);
            guard += 1;
        }
        assert_eq!(written, vec![0, 0, 3, 3, 0, 0, 3, 3, 0, 0, 0, 0]);
        assert_eq!(drawn, vec![0, 3, 0, 0, 3, 3, 0, 0, 3, 3, 0, 0], "VBlank uploads the OAM built between the initializer and RunTasks");
        assert!(xs.iter().all(|&x| x == 0), "an amp_x of 0 never moves x");
        assert_eq!(a.frame, 12, "the task's own life + the script's own poll frame");

        // `ShakeMonInPlace` walks ±2·amp around what the sprite already carries
        // on both axes too (the x series here is the one the test above pins).
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_ShakeMonInPlace",5,1,0,2,4,1],["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (mut written, mut drawn) = (Vec::new(), Vec::new());
        let mut guard = 0;
        while !a.is_done() && guard < 300 {
            a.tick();
            written.push(a.live_mon_shake().1);
            drawn.push(a.mon_shake().1);
            guard += 1;
        }
        assert_eq!(written, vec![-2, 2, 2, -2, -2, 0, 0]);
        assert_eq!(drawn, vec![0, -2, -2, 2, 2, -2, -2], "VBlank uploads the OAM built between the initializer and RunTasks");
    }

    /// `AnimTask_ShakeMon2`'s full square wave on both axes at once: with
    /// `amp_x == amp_y` the two axes carry the *same* number on every frame,
    /// live and drawn alike — the renderer's "y rides x's channel, lag
    /// included" rule, at the task level (M1021).
    #[test]
    fn shake_mon2_amp_y_mirrors_x_frame_for_frame() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_ShakeMon2",5,1,2,2,5,1],["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut frames = 0;
        let mut drawn_xy = Vec::new();
        let mut guard = 0;
        while !a.is_done() && guard < 300 {
            a.tick();
            let live = a.live_mon_shake();
            assert_eq!(live.0, live.1, "the write hits both axes on one frame");
            let drawn = a.mon_shake();
            assert_eq!(drawn.0, drawn.1, "…and the screen takes them together");
            drawn_xy.push(drawn.0);
            frames += 1;
            guard += 1;
        }
        assert_eq!(drawn_xy, vec![0, 2, -2, -2, 2, 2, -2, -2, 2, 2], "VBlank uploads the OAM built between the initializer and RunTasks");
        assert_eq!(frames, 10, "five repeats, one write a frame, plus the clear");
        assert_eq!(a.live_mon_shake(), (0, 0, 0, 0), "cleared on the last write");
    }

    /// M1022: `AnimTask_TranslateMonEllipticalRespectSide` walks **both** axes,
    /// frame for frame, against the ROM's own numbers.  QUICK_ATTACK's script
    /// asks for `…RespectSide, 2, ANIM_ATTACKER, 24, 6, 1, 5` — width 24,
    /// height 6, one lap, speed 5, i.e. a 32-unit angle step and so an
    /// eight-call lap — and M1022's `monsprites` probe of the ROM's `gSprites`
    /// read the attacker's sprite (slot 20) walking `(x2, y2)` = `(16, 2)
    /// (24, 6) (16, 11) (0, 12) (-17, 11) (-24, 6)` on the six frames after the
    /// one the task was created on, with `(0, 0)` on both sides of that run.
    ///
    /// The two series below are the shake tests' pair: what the task *writes*
    /// (`live_mon_shake` — the number the ROM's dump carries, and the one the
    /// six pairs above are compared against) and what the frame *draws*
    /// (`mon_shake`, one frame later, the OAM buffer's own lag).  The creation
    /// frame carries the init's own `func(taskId)` *and* the frame's `RunTasks`
    /// pass, so the opening `(0, 0)` write is already gone by the end of it —
    /// which is exactly why the probe's first pair is `(16, 2)` and not
    /// `(0, 0)`.  The eighth and last call writes `(-17, 11)` and then clears
    /// the sprite in the same breath (that is the call that empties `data[3]`),
    /// so the whole run ends on the `(-24, 6)` above.
    #[test]
    fn translate_mon_elliptical_matches_the_rom_frame_for_frame() {
        // `createvisualtask …, 2` (the subpriority) then the script's own
        // `[animBattler, width, height, laps, speed]`.
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_TranslateMonEllipticalRespectSide",2,0,24,6,1,5],
                     ["waitforvisualfinish"],["end"]]}"#,
        );
        // The attacker is the player, so `ANIM_ATTACKER` is the player's own
        // sprite: `live_mon_shake()` is `(enemy …, player …)`.
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (mut written, mut drawn) = (Vec::new(), Vec::new());
        let mut guard = 0;
        while !a.is_done() && guard < 300 {
            a.tick();
            let live = a.live_mon_shake();
            let paint = a.mon_shake();
            written.push((live.2, live.3));
            drawn.push((paint.2, paint.3));
            guard += 1;
        }
        assert_eq!(
            written,
            vec![
                (16, 2),
                (24, 6),
                (16, 11),
                (0, 12),
                (-17, 11),
                (-24, 6),
                (0, 0), // the dying call: `(-17, 11)` written, then cleared
                (0, 0), // the script's own poll frame: nothing writes it (M1035)
            ],
            "the live `x2`/`y2` writes — the ROM probe's own six pairs, bounded \
             by the invisible opening call and the clear"
        );
        assert_eq!(
            drawn,
            vec![
                (0, 0),
                (0, 0),
                (16, 2),
                (24, 6),
                (16, 11),
                (0, 12),
                (-17, 11),
                (-24, 6),
            ],
            "BuildOamBuffer precedes the elliptical task; its uploaded OAM appears on the next refresh"
        );
        assert_eq!(a.frame, 8, "the task's own life + the script's own poll frame");
        assert_eq!(
            (a.live_mon_shake().2, a.live_mon_shake().3),
            (0, 0),
            "the dying call leaves the sprite home"
        );
        assert_eq!((a.mon_shake().2, a.mon_shake().3), (-24, 6),
            "the uploaded OBJ still carries the last position built before the clear");
    }

    /// The other half of the same task: `...RespectSide`
    /// (src/battle_anim_mon_movement.c:369-374) negates the width when the
    /// **attacker** is not on the player's side — `GetBattlerSide
    /// (gBattleAnimAttacker) != B_SIDE_PLAYER` — which mirrors the path on the
    /// x axis only; the height (and so the whole y series) is untouched.  The
    /// plain `AnimTask_TranslateMonElliptical` does no such thing: SUBMISSION
    /// passes its `-18` itself.
    #[test]
    fn translate_mon_elliptical_respect_side_mirrors_the_foe_only() {
        let respect = db(
            r#"{"E":[["createvisualtask","AnimTask_TranslateMonEllipticalRespectSide",2,0,24,6,1,5],
                     ["waitforvisualfinish"],["end"]]}"#,
        );
        let plain = db(
            r#"{"E":[["createvisualtask","AnimTask_TranslateMonElliptical",2,0,24,6,1,5],
                     ["waitforvisualfinish"],["end"]]}"#,
        );
        let xs = |d: &MoveAnimsDb, attacker_is_player: bool| {
            let mut a = MoveAnim::new(d, "TEST", attacker_is_player, !attacker_is_player, 0).unwrap();
            let mut xs = Vec::new();
            let mut ys = Vec::new();
            let mut guard = 0;
            while !a.is_done() && guard < 300 {
                a.tick();
                let live = a.live_mon_shake();
                // Both runs write the attacker's sprite: slot 0 for the
                // player, slot 1 for the foe.
                let (x, y) = if attacker_is_player { (live.2, live.3) } else { (live.0, live.1) };
                xs.push(x);
                ys.push(y);
                guard += 1;
            }
            (xs, ys)
        };
        let (player_x, player_y) = xs(&respect, true);
        let (foe_x, foe_y) = xs(&respect, false);
        // Seven writes and the script's own poll frame behind the task (M1035).
        assert_eq!(player_x, vec![16, 24, 16, 0, -17, -24, 0, 0]);
        // The mirror is on the *amplitude* before the `>> 8`, so the two paths
        // are not each other's exact negation: `(-24 * 181) >> 8` floors to
        // -17 where `-(24 * 181 >> 8)` would be -16.
        assert_eq!(foe_x, vec![-17, -24, -17, 0, 16, 24, 0, 0]);
        assert_eq!(foe_y, player_y, "only the width is mirrored");
        assert_eq!(player_y, vec![2, 6, 11, 12, 11, 6, 0, 0]);

        let (plain_x, _) = xs(&plain, false);
        assert_eq!(plain_x, player_x, "the plain task never mirrors");
    }

    /// Two laps of the same wheel (TAIL_WHIP's own `…RespectSide, 2, 0, 12, 4,
    /// 2, 3`: width 12, height 4, two laps, speed 3 → a 32-call lap): the wrap
    /// that empties `data[5]` counts the lap down and only the *second* one
    /// destroys the task, so the series repeats on the second lap and the task
    /// dies at the 64th call — on the frame after the one it would have ended
    /// on had the first lap been the last.
    #[test]
    fn translate_mon_elliptical_counts_laps_before_it_dies() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_TranslateMonEllipticalRespectSide",2,0,12,4,2,3],
                     ["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut xs = Vec::new();
        let mut guard = 0;
        while !a.is_done() && guard < 300 {
            a.tick();
            xs.push(a.live_mon_shake().2);
            guard += 1;
        }
        // 64 calls: the creation frame's two, then one a frame, the last of
        // them the one that destroys the task — plus the script's own poll
        // frame, which only sees the death on the next one (M1035).
        assert_eq!(xs.len(), 64);
        assert_eq!(a.frame, 64);
        assert_eq!(xs[31], 0, "the first lap's wrap lands on the origin");
        assert_ne!(xs[30], 0, "…and the write before it is still off it");
        assert_eq!(xs[32..62], xs[0..30], "the second lap repeats the first");
        assert_eq!(xs[62], 0, "the 64th call clears the sprite and dies");
        assert_eq!(xs[63], 0, "and the poll frame behind it writes nothing");
    }

    /// Two shake tasks on the same sprite write *one* field, like the ROM's
    /// `gSprites[].x2`: a `ShakeMon2` pair cancels itself (each flip reads the
    /// value the other just wrote) while the half wave's two tasks agree.
    #[test]
    fn two_shakes_on_one_sprite_share_the_field() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_ShakeMon2",2,1,2,0,6,1],
                     ["createvisualtask","AnimTask_ShakeMon2",2,1,2,0,6,1],
                     ["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut written = Vec::new();
        for _ in 0..4 {
            a.tick();
            written.push(a.live_mon_shake().0);
        }
        // Both tasks flip on the same frames, so the second reads the value
        // the first just wrote and puts it straight back: the sprite parks on
        // whatever the creation frame's last write left (`-amp` here), instead
        // of alternating the way a single task does.
        assert_eq!(written, vec![-2, -2, -2, -2]);
    }

    /// Overlapping `AnimTask_ShakeMon` tasks (e.g. `ReturnStrong`'s four hits
    /// separated by `delay 8` while each 8-shake wave runs 16 frames): the
    /// older task's CB2 flip runs between the newer task's CB1 init (`+amp`)
    /// and CB2 step, leaving `+amp` instead of cancelling to `0`.
    #[test]
    fn overlapping_live_shake_mon_tasks_keep_original_cb1_cb2_order() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_ShakeMon",5,1,6,0,8,1],
                     ["delay",8],
                     ["createvisualtask","AnimTask_ShakeMon",5,1,6,0,8,1],
                     ["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut xs = Vec::new();
        while a.tick() {
            xs.push(a.live_mon_shake().0);
        }
        // Frame 11 (index 10, after 1 create + 8 delay frames): task 1 flips
        // 6->0, task 2 flips 0->6, staying at +6 through task 1's exit.
        assert_eq!(&xs[10..16], &[6, 6, 6, 6, 6, 6]);
    }

    /// The sides the shake tasks can and cannot reach in a single battle:
    /// GROWL's second task names side 3 (the target's partner) and the ROM
    /// destroys it on the spot — the first one is the only shake there is.
    #[test]
    fn shake_sides_without_a_partner_never_move_anything() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_ShakeMon2",2,3,1,0,9,1],["delay",4],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        for _ in 0..6 {
            a.tick();
            assert_eq!(a.mon_shake(), (0, 0, 0, 0));
        }
    }

    /// `AnimTask_ShakeMonInPlace` walks ±2·amp *around* the offset the sprite
    /// already carries and hands back a half step (src/battle_anim_mon_movement
    /// .c:198-250).  (amp 2, shakes 4, delay 1) walks `-2 +2 -2 +2`: the init
    /// adds `+amp`, the first body call is the even one and takes `2·amp` back
    /// off, and the last write is the `-amp/2` half step that lands on 0.
    #[test]
    fn shake_mon_in_place_walks_around_the_current_offset() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_ShakeMonInPlace",2,1,2,0,4,1],["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (mut written, mut drawn) = (Vec::new(), Vec::new());
        let mut guard = 0;
        while !a.is_done() && guard < 300 {
            a.tick();
            written.push(a.live_mon_shake().0);
            drawn.push(a.mon_shake().0);
            guard += 1;
        }
        assert_eq!(written, vec![-2, 2, 2, -2, -2, 0, 0]);
        assert_eq!(drawn, vec![0, -2, -2, 2, 2, -2, -2], "VBlank uploads the OAM built between the initializer and RunTasks");
    }

    /// `AnimTask_Splash` (MUD_SPORT): one hop is 38 body calls — eight frames
    /// of `+3` steps to 24, eight flat at 24, the thirteen-frame case 2 (twelve
    /// `-2` writes and the bare switch) and case 3's nine, the last of which is
    /// the affine table's `END` that zeroes y2.  The port writes the decomp's
    /// own arithmetic into the sprite-offset field (`live_mon_shake`), which is
    /// why the hop rides the renderer like a shake does.
    #[test]
    fn anim_task_splash_walks_mud_sports_y2() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_Splash",2,0,2],
                     ["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut dy = Vec::new();
        let mut guard = 0;
        while !a.is_done() && guard < 400 {
            a.tick();
            // The attacker is the player here: the 4th component.
            dy.push(a.live_mon_shake().3);
            guard += 1;
        }
        let mut hop: Vec<i32> = (1..=8).map(|k| 3 * k).collect(); // 3 … 24
        hop.extend(std::iter::repeat(24).take(8)); // the flat case 1
        hop.extend((1..=12).map(|k| 24 - 2 * k)); // 22 … 0
        hop.push(0); // case 2's switch frame writes nothing
        hop.extend(std::iter::repeat(0).take(9)); // case 3, END on the last
        assert_eq!(hop.len(), 38);
        assert_eq!(&dy[..38], &hop[..], "the first hop");
        assert_eq!(&dy[38..76], &hop[..], "the second hop repeats it");
        // …plus the `waitforvisualfinish` poll frame that sees the last call's
        // death (M1035).
        assert_eq!(dy.len(), 77, "two hops, and the script a frame behind");
        assert_eq!(a.frame, 77, "38 calls a hop, created on the first frame");
    }

    /// `AnimTask_Splash` with a hop count of 0 destroys itself inside its own
    /// init, and the hop count is what bounds the task: six hops (MUD_SPORT's
    /// own call) is 228 frames of the task, and the script's own `end` rides
    /// the poll frame that reads the last call's death (M1035) — 229.
    #[test]
    fn anim_task_splash_ends_after_the_last_hop() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_Splash",2,0,6],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut guard = 0;
        while !a.is_done() && guard < 400 {
            a.tick();
            guard += 1;
        }
        assert_eq!(a.frame, 229, "6 hops x 38 frames, + the poll frame");
        assert_eq!(a.live_mon_shake().3, 0, "the last END clears y2");
        assert!(a.visual_tasks.is_empty(), "and the task is gone");

        let d = db(r#"{"E":[["createvisualtask","AnimTask_Splash",2,0,0],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.tick();
        assert!(a.visual_tasks.is_empty(), "0 hops queues nothing at all");
        assert_eq!(a.live_mon_shake().3, 0, "and never moves the mon");
    }

    /// `AnimTask_SmokescreenImpact`: the init spawns the four-quadrant puff on
    /// the target and destroys the task on the spot, so it never holds a
    /// `waitforvisualfinish` — the ROM's `gAnimVisualTaskCount` nets to zero on
    /// the frame the script creates it (which is what the port's task list has
    /// to show).  The quadrants themselves are *not* in that count either (the
    /// ROM makes them with `CreateSprite`).
    #[test]
    fn anim_task_smokescreen_impact_leaves_the_count_alone() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_SmokescreenImpact",2],
                     ["delay",20],["end"]]}"#,
        );
        // The target is the player, so the puff lands on the player's mon.
        let mut a = MoveAnim::new(&d, "TEST", false, true, 0).unwrap();
        a.tick();
        assert!(
            a.visual_tasks.is_empty(),
            "the task destroys itself where it spawned"
        );
        assert!(
            !a.counted_sprite_alive(),
            "and the quadrants are not in gAnimVisualTaskCount"
        );
        let quadrants: Vec<_> = a.sprites().iter()
            .map(|s| (s.x, s.y, s.flip, s.counted)).collect();
        assert_eq!(quadrants, vec![
            (-8, -8, (false, false), false), (8, -8, (true, false), false),
            (-8, 8, (false, true), false), (8, 8, (true, true), false),
        ]);
        for _ in 0..20 {
            a.tick();
            assert!(a.visual_tasks.is_empty());
        }
    }

    /// `AnimTask_ShakeBattleTerrain` (`ShakeBattleTerrain`): ROCK_TOMB's seven
    /// calls. Track the CPU's BG3 writes independently of the following
    /// VBlank upload. The two axes must have the same delay.
    /// `[2, 0, 10, 1]` (the opening shake) and `[0, 2, 3, 1]` (the four that
    /// follow the falling rocks).
    #[test]
    fn anim_task_shake_battle_terrain_toggles_and_restores() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_ShakeBattleTerrain",2,2,0,10,1],
                     ["waitforvisualfinish"],
                     ["createvisualtask","AnimTask_ShakeBattleTerrain",2,0,2,3,1],
                     ["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        // The creation frame spends the init's own call (which only walks
        // `tTimer` down from 1) and the frame's task pass — the toggle — so the
        // scroll is already at -2 on the first frame the test can look at.
        a.tick();
        let mut xs = vec![a.cpu_terrain_x()];
        let mut ys = vec![a.cpu_terrain_y()];
        assert_eq!((a.terrain_x(), a.terrain_y()), (0, 0));
        for _ in 0..17 {
            a.tick();
            assert_eq!(a.terrain_x(), *xs.last().unwrap());
            xs.push(a.cpu_terrain_x());
            ys.push(a.cpu_terrain_y());
        }
        let mut want = Vec::new();
        for k in 0..9 {
            let x = if k % 2 == 0 { -2 } else { 2 };
            want.extend(std::iter::repeat(x).take(2));
        }
        assert_eq!(xs, want, "nine shakes of +/-2, every second frame");
        assert_eq!(ys, vec![0; 18], "yOffset 0 never moves the vertical");
        assert_eq!(a.visual_tasks.len(), 1, "still on the list");

        // The tenth toggle is the one that empties `tNumShakes`: it restores
        // both registers in the same call it destroys itself in.  The script's
        // `waitforvisualfinish` only sees that death on the next frame (M1035:
        // the poll reads the counter the frame before it ran), so the second
        // task is created one frame behind it.
        a.tick();
        assert_eq!(a.cpu_terrain_x(), 0, "the tenth toggle restores the scroll");
        assert!(
            a.visual_tasks.is_empty(),
            "the script's wait has not seen the death yet"
        );
        a.tick();
        assert_eq!(
            a.visual_tasks.len(),
            1,
            "the wait passes a frame on, and the second task is created behind it"
        );

        // The vertical half: `[0, 2, 3, 1]` puts the register on `-2` with its
        // opening toggle and leaves it there — the ROM's `gBattle_BG3_Y ==
        // -tYOffset` compares a **u16** against a negative `int` and can never
        // be true, so the middle `0` the source reads as reachable is not.
        // M1034 measured the ROM's own register (0x02022982) at 0xFFFE for four
        // frames per group while `tNumShakes` walked 3→2→1, which is this
        // sequence: held at -2 until the third toggle resets it.  The
        // horizontal register stays at 0: its offset is 0, so the toggle cannot
        // move it.
        let mut ys = vec![a.cpu_terrain_y()];
        let mut xs = vec![a.cpu_terrain_x()];
        assert_eq!((a.terrain_x(), a.terrain_y()), (0, 0));
        for _ in 0..4 {
            a.tick();
            assert_eq!(a.terrain_y(), *ys.last().unwrap());
            ys.push(a.cpu_terrain_y());
            xs.push(a.cpu_terrain_x());
        }
        assert_eq!(
            ys,
            vec![-2, -2, -2, -2, 0],
            "held at -2 until the destroying toggle restores it"
        );
        assert_eq!(xs, vec![0; 5], "yOffset-only shakes leave the scroll alone");
        assert!(a.visual_tasks.is_empty());
        // The same one-frame lag on this side's gate: `end` lands on the poll
        // frame behind the destroying call.
        a.tick();
        assert!(a.is_done(), "and the script's own end rides the last call");
    }

    /// `AnimTask_RotateMonToSideAndRestore` (`RotateMonToSide`): PECK's tilt,
    /// `[3, -768, ANIM_TARGET, 2]`.  Every call adds the step to the rotation
    /// and writes the compensation `SetBattlerSpriteYOffsetFromRotation` puts
    /// on the sprite — `|sin(rot)| >> 3` — which M1027's ROM probe read off
    /// PECK's target sprite as `2 4 7 4 2` over five frames, then 0 on the
    /// reset.  `mon_rotation` is the task's own write (what a ROM probe's
    /// `gOamMatrices` reading pairs with frame for frame) and
    /// `drawn_mon_rotation` the same value one frame on — the channel
    /// `battle.rs` draws the tilt from (M1029); the frame count is what bounds
    /// PECK's `waitforvisualfinish`.
    #[test]
    fn anim_task_rotate_mon_to_side_walks_pecks_rotation() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_RotateMonToSideAndRestore",2,3,-768,1,2],
                     ["waitforvisualfinish"],["end"]]}"#,
        );
        // The attacker is the player, so the target is the enemy: slot 1, the
        // second component of `live_mon_shake` and the *first* of the rotation
        // channel's `(enemy, player)` pair.
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut ys = Vec::new();
        let mut rots = Vec::new();
        let mut drawn = Vec::new();
        for _ in 0..5 {
            a.tick();
            ys.push(a.live_mon_shake().1);
            rots.push(a.mon_rotation().0);
            drawn.push(a.drawn_mon_rotation().0);
        }
        assert_eq!(ys, vec![2, 4, 7, 4, 2], "the ROM probe's own five values");
        assert_eq!(
            rots,
            vec![
                Some(-768),
                Some(-1536),
                Some(-2304),
                Some(-1536),
                Some(-768),
            ],
            "3 + 3 calls: out to -2304 and back"
        );
        // `RunTasks` executes after `BuildOamBuffer`, so `SetSpriteRotScale`
        // misses the creation frame's OAM buffer build and lands two display
        // frames after the command (matching BPRE v1.0 PECK f005 upright,
        // f006 = -768).
        assert_eq!(
            drawn,
            vec![
                None,
                None,
                Some(-768),
                Some(-1536),
                Some(-2304),
            ],
            "the drawn tilt carries the BuildOamBuffer-before-RunTasks two-frame lag"
        );
        a.tick();
        assert_eq!(a.live_mon_shake().1, 0, "the reset puts the sprite back");
        assert_eq!(a.mon_rotation().0, Some(0), "the reset is an identity matrix");
        assert_eq!(
            a.drawn_mon_rotation().0,
            Some(-1536),
            "the screen carries the uploaded OAM buffer from two ticks back"
        );
        assert!(
            !a.tick(),
            "the script's own end lands on the frame after the last call"
        );
        assert_eq!(
            a.drawn_mon_rotation().0,
            Some(-768),
            "the frame it ends on carries the penultimate tilt before the animation drops"
        );
        assert!(a.visual_tasks.is_empty(), "six calls: two legs of three");
        assert!(a.is_done(), "the script's own wait passes with it");
        assert_eq!(a.frame, 7);

        // The mirror: with the named battler on the player's side the step
        // keeps its sign and the tilt runs the other way.  The same call with
        // the target *on the player's side* is the un-mirrored case, and the
        // sine's own shape shows the difference — `0 1 2 1 0` rather than
        // PECK's `2 4 7 4 2` (the ROM's own table is `-19 -38 -56` for the
        // mirrored rotation against `+6 +12 +18` for this one).
        let mut b = MoveAnim::new(&d, "TEST", false, true, 0).unwrap();
        let mut ys = Vec::new();
        let mut rots = Vec::new();
        for _ in 0..5 {
            b.tick();
            ys.push(b.live_mon_shake().3);
            rots.push(b.mon_rotation().1);
        }
        assert_eq!(ys, vec![2, 4, 7, 4, 2], "the sine's magnitude is the same");
        assert_eq!(
            rots,
            vec![Some(768), Some(1536), Some(2304), Some(1536), Some(768)],
            "but the player's own sprite turns the other way"
        );
    }

    /// `AnimTask_RotateMonSpriteToSide` (`RotateMonToSide::to_side`), mode 2,
    /// on the **foe's** sprite: LOW_KICK's own call, `[6, 384, ANIM_TARGET, 2]`.
    /// The named battler is the target and the target is the enemy, so `data[7]`
    /// is 0: the walk keeps the script's sign (no mirror) and
    /// `SetBattlerSpriteYOffsetFromRotation` never runs — which is exactly what
    /// M1030's ROM probe read off LOW_KICK's target sprite: the matrix walks
    /// `(255,6,-6,255) (255,18,-18,255) … (249,-56,56,249)` — `384 … 2304` —
    /// and back, with the sprite's own `y2` sitting at 0 throughout.
    #[test]
    fn anim_task_rotate_mon_sprite_to_side_walks_low_kicks_foe() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_RotateMonSpriteToSide",2,6,384,1,2],
                     ["waitforvisualfinish"],["end"]]}"#,
        );
        // The attacker is the player, so the target is the enemy — the channel's
        // `(enemy, player)` halves and `live_mon_shake`'s second slot.
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut rots = Vec::new();
        let mut drawn = Vec::new();
        let mut ys = Vec::new();
        for _ in 0..12 {
            a.tick();
            rots.push(a.mon_rotation().0);
            drawn.push(a.drawn_mon_rotation().0);
            ys.push(a.live_mon_shake().1);
        }
        assert_eq!(
            rots,
            vec![
                Some(384),
                Some(768),
                Some(1152),
                Some(1536),
                Some(1920),
                Some(2304),
                Some(1920),
                Some(1536),
                Some(1152),
                Some(768),
                Some(384),
                Some(0),
            ],
            "six calls out and six back, the last one the reset"
        );
        assert_eq!(
            ys,
            vec![0; 12],
            "a tilt of a foe's sprite gets no y compensation"
        );
        assert_eq!(
            drawn,
            vec![
                None,
                None,
                Some(384),
                Some(768),
                Some(1152),
                Some(1536),
                Some(1920),
                Some(2304),
                Some(1920),
                Some(1536),
                Some(1152),
                Some(768),
            ],
            "the screen carries the uploaded OAM buffer from two ticks back"
        );
        assert!(a.visual_tasks.is_empty(), "twelve calls: two legs of six");
        // The destroy lands in this frame's task pass; the poll behind it reads
        // the count the frame before (M1035), so `end` follows one frame on.
        assert!(!a.is_done(), "the wait has not seen the death yet");
        a.tick();
        assert!(a.is_done(), "the script's own wait passes with it");
        assert_eq!(
            a.frame, 13,
            "the task's first call is its creation frame, the script's end the one behind it"
        );
        assert_eq!(
            a.mon_rotation().0,
            Some(0),
            "and the sprite keeps the identity matrix `ResetSpriteRotScale` wrote"
        );
    }

    /// The same task with the mon on the **player's** side: FURY_ATTACK's own
    /// call, `[4, 256, ANIM_ATTACKER, 2]`.  `data[7]` is 1 there, which is both
    /// the negation (`data[4]` runs the other way) and the y compensation —
    /// `|sin| >> 3` of the walk `-256 -512 -768 -1024` and back, the ROM's own
    /// `y2 = 1 2 3 2 1` over the middle five frames with the matrix
    /// `(255,6,-6,255) … (254,25,-25,254)` two frames behind it (M1030).
    #[test]
    fn anim_task_rotate_mon_sprite_to_side_compensates_the_players_sprite() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_RotateMonSpriteToSide",2,4,256,0,2],
                     ["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut rots = Vec::new();
        let mut ys = Vec::new();
        for _ in 0..8 {
            a.tick();
            rots.push(a.mon_rotation().1);
            // Slot 0 is the player's sprite: `live_mon_shake`'s *third* value.
            ys.push(a.live_mon_shake().3);
        }
        assert_eq!(
            rots,
            vec![
                Some(-256),
                Some(-512),
                Some(-768),
                Some(-1024),
                Some(-768),
                Some(-512),
                Some(-256),
                Some(0),
            ],
            "the player's side mirrors the step the script passed"
        );
        assert_eq!(
            ys,
            vec![0, 1, 2, 3, 2, 1, 0, 0],
            "and the compensation is the ROM probe's own `1 2 3 2 1` on frames 2..6"
        );
        assert!(a.visual_tasks.is_empty(), "eight calls: two legs of four");
        assert_eq!(a.frame, 8);
        assert_eq!(a.live_mon_shake().3, 0, "the reset puts the sprite back");
    }

    /// The pair DOUBLE_EDGE's script runs (`data/battle_anim_scripts.s:816-823`):
    /// `[8, -256, ANIM_ATTACKER, 0]` and then `[8, -256, ANIM_ATTACKER, 1]`.
    /// The first is a **mode 0** leg, which destroys itself *without*
    /// `ResetSpriteRotScale` — so the sprite keeps the tilt (and the `y2`) for
    /// the frames between the two tasks, and the second task starts from
    /// `args[0] * args[1]` (the far end the ROM's init hard-codes), carrying the
    /// spin on to `4096` before its own reset.  M1030's ROM probe read the same
    /// two legs off DOUBLE_EDGE's own sprite: `y2 = 0 1 2 3 3 4 5 6` over the
    /// first eight calls, six frames of `6` with the tilt still standing, then
    /// `7 7 8 9 10 10 11 12` for the second leg and the identity matrix.
    #[test]
    fn rotate_mon_sprite_to_side_hands_a_mode_0_leg_to_the_next_task() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_RotateMonSpriteToSide",2,8,-256,0,0],
                     ["waitforvisualfinish"],["delay",5],
                     ["createvisualtask","AnimTask_RotateMonSpriteToSide",2,8,-256,0,1],
                     ["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut ys = Vec::new();
        let mut rots = Vec::new();
        for _ in 0..8 {
            a.tick();
            ys.push(a.live_mon_shake().3);
            rots.push(a.mon_rotation().1);
        }
        assert_eq!(ys, vec![0, 1, 2, 3, 3, 4, 5, 6], "the first leg's sine over 8");
        assert_eq!(
            rots.last().copied(),
            Some(Some(2048)),
            "eight calls of +256 (the mirror of -256)"
        );
        // The mode 0 leg is gone inside that same frame — and the tilt it left
        // is not: the matrix belongs to the sprite, so the frames with no task
        // on it (the script's `delay` here, DOUBLE_EDGE's own shake sprites)
        // keep drawing the walk's far end.
        assert!(a.visual_tasks.is_empty(), "mode 0 destroys without a reset");
        for i in 0..5 {
            a.tick();
            assert!(a.visual_tasks.is_empty(), "nothing writes the sprite yet");
            assert_eq!(
                (a.mon_rotation().1, a.live_mon_shake().3),
                (Some(2048), 6),
                "the sprite keeps the tilt a task walked away from"
            );
            assert_eq!(
                a.drawn_mon_rotation().1,
                Some(if i == 0 { 1792 } else { 2048 }),
                "…and the screen catches up after the two-frame OAM lag and holds 2048"
            );
        }
        // The second task: mode 1, so its init starts the walk at
        // `args[0] * args[1]` negated — the same 2048 — and its eight calls
        // carry the spin on to 4096, where it resets the sprite instead of
        // leaving it tilted.  (The `delay` swaps the callback back on the
        // frame before the creation, so the first call lands two frames on.)
        a.tick();
        assert!(a.visual_tasks.is_empty(), "the delay's own last countdown");
        a.tick();
        assert!(a.visual_tasks.is_empty(), "the wait's own last frame");
        // The first `waitforvisualfinish` released a frame later than the task
        // (M1035), so the `delay` — and everything behind it — is a frame on
        // too: the second task is created here, with its first call.
        a.tick();
        assert_eq!(a.visual_tasks.len(), 1, "the second task's own frame");
        let mut rots = vec![a.mon_rotation().1];
        let mut ys = vec![a.live_mon_shake().3];
        for _ in 0..7 {
            a.tick();
            rots.push(a.mon_rotation().1);
            ys.push(a.live_mon_shake().3);
        }
        assert_eq!(
            rots,
            vec![
                Some(2304),
                Some(2560),
                Some(2816),
                Some(3072),
                Some(3328),
                Some(3584),
                Some(3840),
                Some(0),
            ],
            "the unwinding leg carries on from the far end, then resets"
        );
        // The ROM's own last call writes `y2 = 12` and leaves it standing —
        // `ResetSpriteRotScale` does not touch the field — and takes it back
        // down with the `gSlideMonToOriginalPosSpriteTemplate` it creates two
        // frames later (M1030's probe read `9 7 4 2 0` off the ROM's own
        // sprite). The slide starts with that same last offset.
        assert_eq!(ys, vec![7, 7, 8, 9, 10, 10, 11, 12], "…with the sine over 8");
        assert_eq!(
            (a.mon_rotation().1, a.live_mon_shake().3),
            (Some(0), 12),
            "the reset squares the sprite again"
        );
        assert!(!a.is_done(), "the poll has not seen the death yet");
        a.tick();
        assert!(
            a.is_done(),
            "the script's own end lands the frame after the last call"
        );
    }

    /// BPRE v1.0 AnimTask_ElectricBolt and its uncounted child sprites.
    #[test]
    fn thunderbolt_orb_and_flashing_sparks_match_the_original_callbacks() {
        let d = db(r#"{"E":[["createsprite","gThunderboltOrbSpriteTemplate",1,3,44,0,0,3],
            ["createsprite","gSparkElectricityFlashingSpriteTemplate",1,4,0,0,32,44,0,40,2,-32765],
            ["waitforvisualfinish"],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.species = ["CHARMANDER".into(), "SQUIRTLE".into()];
        // BPRE frames 105 and 107..110. Frame 106 retains the previous OAM.
        for (x, y, spark_hidden, orb_hidden) in [
            (26,17,false,false), (29,-13,true,false), (6,-32,true,false),
            (-23,-23,true,true), (-32,6,false,true),
        ] {
            a.tick();
            let orb = &a.sprites()[0];
            let spark = &a.sprites()[1];
            assert_eq!(MoveAnim::offset(spark), (x,y));
            assert_eq!(MoveAnim::sprite_hidden(spark), spark_hidden);
            assert_eq!(MoveAnim::sprite_hidden(orb), orb_hidden);
            assert_eq!(spark.anchor_override, Some(ANIM_TARGET));
            assert_eq!(MoveAnim::sprite_tile_layout(spark), Some((16,16,8)));
        }
        for _ in 5..43 { a.tick(); }
        assert_eq!(a.sprites().len(), 2);
        a.tick();
        assert_eq!(a.sprites().len(), 1);
        assert!(MoveAnim::sprite_hidden(&a.sprites()[0]));
        a.tick();
        assert!(a.sprites().is_empty());
    }

    #[test]
    fn electric_bolt_segments_match_the_original_spawn_pattern_and_oam() {
        for wide in [false, true] {
            let script = format!(r#"{{"E":[["createvisualtask","AnimTask_ElectricBolt",5,0,-44,{}],["delay",40],["end"]]}}"#, i32::from(wide));
            let d = db(&script);
            let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
            a.species = ["CHARMANDER".into(), "SQUIRTLE".into()];
            for frame in 0..24 {
                a.tick();
                let mut expected = Vec::new();
                for i in 0..5 {
                    if (2*i..2*i+14).contains(&frame) {
                        let tile = if wide { 8 + i%4*4 } else { i%4 };
                        expected.push((176, 12+i*16, if wide {16} else {8}, 16, tile));
                    }
                }
                let actual: Vec<_> = a.sprites().iter().map(|sp| {
                    assert!(!sp.counted);
                    assert_eq!((sp.oam_priority, sp.subpriority), (2, 2));
                    let (w, h, tile) = MoveAnim::sprite_tile_layout(sp).unwrap();
                    (a.anchor(sp.side).coord_x() + i32::from(sp.x),
                     a.pic_offset_y_side(sp.side) + i32::from(sp.y), w, h, tile)
                }).collect();
                assert_eq!(actual, expected, "callback {frame}, wide {wide}");
            }
        }
    }

    #[test]
    fn anim_task_electric_bolt_runs_eleven_calls() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_ElectricBolt",5,0,-44,0],
                     ["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        for frame in 1..=10 {
            a.tick();
            assert_eq!(a.visual_tasks.len(), 1, "alive on call {frame}");
        }
        a.tick();
        assert!(a.visual_tasks.is_empty(), "the eleventh call destroys it");
        // The destroy lands in the frame's task pass, and the script's own
        // poll reads the count as of the frame before (M1035): `end` follows
        // on the twelfth.
        assert!(!a.is_done(), "the poll has not seen the death yet");
        a.tick();
        assert!(a.is_done(), "and the script's own end follows it");
        assert_eq!(a.frame, 12);
        assert_eq!(a.sprites().len(), 5);
        assert!(a.sprites().iter().all(|sp| !sp.counted),
                "the five remaining segments do not hold Cmd_end");
    }

    /// `AnimTask_CreateSpotlight` (ENCORE / FLATTER): the init arms window 1
    /// and destroys the task in the same callback, so the
    /// `waitforvisualfinish` right behind it does not cost a frame — the same
    /// accounting its twin `AnimTask_RemoveSpotlight` already had.  (The
    /// window planes themselves are not in the port's renderer, so the visible
    /// effect is the same either way; what changes is the script's timeline.)
    #[test]
    fn anim_task_create_spotlight_leaves_the_count_alone() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_CreateSpotlight",2],
                     ["waitforvisualfinish"],["delay",16],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.tick();
        assert!(a.visual_tasks.is_empty(), "nothing queued");
        assert!(!a.counted_sprite_alive(), "and no sprite either");
        let (frames, _) = run(&mut a, 60);
        assert_eq!(frames, 19, "the delay's own switch frame, then end");
    }

    #[test]
    fn every_move_terminates_within_budget() {
        let d = MoveAnimsDb::shared();
        let mut worst = 0u32;
        let mut total_sfx = 0usize;
        for name in d.move_names() {
            let mut a = MoveAnim::new(d, name, true, false, 0)
                .unwrap_or_else(|| panic!("{name} has no entry"));
            let mut guard = 0;
            while !a.is_done() && guard < 2000 {
                a.tick();
                guard += 1;
            }
            assert!(a.is_done(), "{name} did not terminate in 2000 frames");
            worst = worst.max(a.frame);
            total_sfx += a.sfx_log.len();
        }
        assert_eq!(d.move_names().len(), 356);
        assert!(worst < 2000, "worst-case animation ran {worst} frames");
        assert!(total_sfx > 500, "suspiciously few SFX events: {total_sfx}");
    }
    /// A `call` whose label runs off its own end falls through to the label
    /// after the *caller* — the interpreter must keep `entry_name` in step
    /// with `entry`, or the fall-through lands inside (or right after) the
    /// callee (SWALLOW re-ran its `SwallowEffect` this way, docs/regression-m458).
    #[test]
    fn call_fallthrough_uses_the_callers_label() {
        let text = r#"{
          "moves": {"TEST": {"id": 1, "entry": "E"}},
          "labels": {
            "E": [["call", "Helper"]],
            "Helper": [["delay", 1], ["return"]],
            "Wrong": [["delay", 60]],
            "Done": [["end"]]
          },
          "label_order": ["E", "Helper", "Wrong", "Done"]
        }"#;
        let d: MoveAnimsDb = serde_json::from_str(text).expect("test db");
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).expect("entry");
        let mut guard = 0;
        while !a.is_done() && guard < 200 {
            a.tick();
            guard += 1;
        }
        assert!(a.is_done(), "the script terminates");
        assert!(
            a.frame < 12,
            "the fall-through must reach Done, not Wrong (ran {} frames)",
            a.frame
        );
    }

    /// M554: the move animations' own cries (`SoundTask_PlayCry*`,
    /// src/battle_anim_sound_tasks.c:126-300) land in `cry_log` with the side
    /// the script named.
    #[test]
    fn cry_tasks_log_their_side_and_mode() {
        use firered_data::cries::CryMode;
        // Howl's script: `createvisualtask SoundTask_PlayCryHighPitch, 2, 0`
        // (data/battle_anim_scripts.s:5066-5070) — one high-pitched cry for
        // ANIM_ATTACKER (0).
        let d = db(r#"{"E":[["createvisualtask","SoundTask_PlayCryHighPitch",2,0],
                     ["createvisualtask","SoundTask_WaitForCry",5],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        run(&mut a, 300);
        assert_eq!(a.cry_log.len(), 1);
        assert_eq!(a.cry_log[0].mode, CryMode::HighPitch);
        assert_eq!(a.cry_log[0].side, 0);
        assert!(a.attacker_is_player());

        // Roar / Growl: `SoundTask_PlayDoubleCry, 2, side, ROAR|GROWL` plays
        // one mode now and the other once the cry is through
        // (src/battle_anim_sound_tasks.c:158-230) — the second is CRY_HOLD_FRAMES
        // behind the first.
        let d = db(r#"{"E":[["createvisualtask","SoundTask_PlayDoubleCry",2,1,2],
                     ["createvisualtask","SoundTask_WaitForCry",5],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", false, true, 0).unwrap();
        run(&mut a, 300);
        let modes: Vec<CryMode> = a.cry_log.iter().map(|c| c.mode).collect();
        assert_eq!(modes, vec![CryMode::Roar1, CryMode::Roar2]);
        assert_eq!(a.cry_log[1].frame - a.cry_log[0].frame, CRY_HOLD_FRAMES);
        assert!(a.cry_log.iter().all(|c| c.side == 1), "ANIM_TARGET's cry");
        assert!(!a.attacker_is_player(), "the foe swung this one");

        let d = db(r#"{"E":[["createvisualtask","SoundTask_PlayDoubleCry",2,0,255],
                     ["createvisualtask","SoundTask_WaitForCry",5],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        run(&mut a, 300);
        let modes: Vec<CryMode> = a.cry_log.iter().map(|c| c.mode).collect();
        assert_eq!(modes, vec![CryMode::Growl1, CryMode::Growl2]);

        // Hyper Voice: the reversed echo, then its tail
        // (src/battle_anim_sound_tasks.c:240-300).
        let d = db(r#"{"E":[["createvisualtask","SoundTask_PlayCryWithEcho",2],
                     ["createvisualtask","SoundTask_WaitForCry",5],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        run(&mut a, 300);
        let modes: Vec<CryMode> = a.cry_log.iter().map(|c| c.mode).collect();
        assert_eq!(modes, vec![CryMode::EchoStart, CryMode::EchoEnd]);
        assert_eq!(a.cry_log[1].frame - a.cry_log[0].frame, CRY_HOLD_FRAMES);
    }

    /// The four real moves that carry these tasks do emit through them: the
    /// interpreter runs the shipped scripts, so this is what pins the port's
    /// dispatch to the actual labels.
    #[test]
    fn the_sound_moves_emit_their_cries() {
        use firered_data::cries::CryMode;
        let db = MoveAnimsDb::shared();
        let want: [(&str, Vec<CryMode>); 4] = [
            ("HOWL", vec![CryMode::HighPitch]),
            ("ROAR", vec![CryMode::Roar1, CryMode::Roar2]),
            ("GROWL", vec![CryMode::Growl1, CryMode::Growl2]),
            ("HYPER_VOICE", vec![CryMode::EchoStart, CryMode::EchoEnd, CryMode::EchoStart, CryMode::EchoEnd]),
        ];
        for (name, modes) in want {
            let mut a = MoveAnim::new(db, name, true, false, 0)
                .unwrap_or_else(|| panic!("{name} has an animation script"));
            let mut guard = 0;
            while !a.is_done() && guard < 2000 {
                a.tick();
                guard += 1;
            }
            let got: Vec<CryMode> = a.cry_log.iter().map(|c| c.mode).collect();
            assert_eq!(got, modes, "{name}");
            assert!(
                !a.cry_log.is_empty(),
                "{name}: the cry tasks must not be skipped"
            );
            // Every cue's `side` names a battler the single-battle layout has.
            assert!(a.cry_log.iter().all(|c| c.side == 0 || c.side == 1), "{name}");
        }
    }

    /// M866: Water Gun's droplet (`gWaterGunDropletSpriteTemplate`) is a real
    /// affine-anim sprite — the script spawns three of them over the impact —
    /// so the run's own sprite log carries them and the animation lasts until
    /// the last one's `args[4]` flight is over (the ROM's own timeline).
    #[test]
    fn water_gun_spawns_its_wobbling_droplets() {
        let db = firered_data::move_anims::MoveAnimsDb::shared();
        let mut a = MoveAnim::new(db, "WATER_GUN", true, false, 0).expect("script");
        let mut guard = 0;
        let mut droplets = 0;
        let mut with_affine = 0;
        while !a.is_done() && guard < 400 {
            a.tick();
            guard += 1;
            for s in a.sprites.iter() {
                if s.template == "gWaterGunDropletSpriteTemplate" && s.age == 0 {
                    droplets += 1;
                    if s.affine.is_some() {
                        with_affine += 1;
                    }
                }
            }
        }
        assert_eq!(droplets, 3, "the script's three droplets");
        assert_eq!(with_affine, 3, "each carries its affine runner");
        assert!(guard >= 100, "the animation runs past the droplets: {guard}");
    }

    /// M571: spawn one sprite/task by itself, wait it out, and report the
    /// frame the trailing SE lands on — the ported lifetime plus the spawn
    /// frame.  Reverting a template to the declared default (`Fixed { total:
    /// 25 }`) moves this number, so every assertion below doubles as an
    /// undo-tripwire for that one port.
    fn spawn_end_frame(spawn: &str) -> u32 {
        let text = format!(
            r#"{{"moves":{{"TEST":{{"id":1,"entry":"E"}}}},"labels":{{"E":[{spawn},["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}}}"#
        );
        let d: MoveAnimsDb = serde_json::from_str(&text).expect("test db");
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 400);
        assert_eq!(sfx.len(), 1, "the trailing SE still plays");
        assert_eq!(frames, sfx[0].0, "the SE lands on the last frame");
        frames
    }

    /// AnimBowMon (src/battle_anim_effects_1.c:4451-4556): args[0] picks the
    /// phase chain — Step1's data[0]=6 TranslateSpriteLinearById leg plus
    /// Step1_Callback's four rotation frames, Step2's four linear frames,
    /// Step3 counting data[0] past 8 plus Step3_Callback's three rotation
    /// frames, and Step4 (destroy on its first step) for anything else.
    #[test]
    fn bow_mon_variant_lifetimes() {
        for (variant, end_frame) in [(0, 14), (1, 8), (2, 14), (3, 3)] {
            let got = spawn_end_frame(&format!(
                r#"["createsprite","gBowMonSpriteTemplate",0,2,{variant}]"#
            ));
            assert_eq!(got, end_frame, "BowMon variant {variant}");
        }
    }

    /// AnimAbsorptionOrb_Step (src/battle_anim_effects_1.c:2357-2373): the
    /// orb counts args[3] down in data[0] and dies on the step after it
    /// reaches 0.
    #[test]
    fn absorption_orb_counts_down_args3() {
        let long = spawn_end_frame(
            r#"["createsprite","gAbsorptionOrbSpriteTemplate",0,2,0,0,0,30]"#,
        );
        let short = spawn_end_frame(
            r#"["createsprite","gAbsorptionOrbSpriteTemplate",0,2,0,0,0,10]"#,
        );
        assert_eq!((short, long), (12, 32), "args[3] sets the orb's life, + the poll frame");
    }

    /// AnimTask_ShakeTargetBasedOnMovePowerOrDmg_Step
    /// (src/battle_anim_mon_movement.c:872-940): one mirror every args[1]+1
    /// frames, destroyed on the args[2]th one.
    #[test]
    fn shake_target_based_on_move_power_or_dmg_is_args_driven() {
        let spaced = spawn_end_frame(
            r#"["createvisualtask","AnimTask_ShakeTargetBasedOnMovePowerOrDmg",2,0,1,10,1,0]"#,
        );
        // args[1] = 0 packs the mirrors back to back: 4 mirrors of one frame.
        let packed = spawn_end_frame(
            r#"["createvisualtask","AnimTask_ShakeTargetBasedOnMovePowerOrDmg",2,0,0,4,1,0]"#,
        );
        assert_eq!((spaced, packed), (21, 5));
    }

    /// AnimTask_MetallicShine_Step (src/battle_anim_dark.c:833-862):
    /// data[10] sweeps +4 a frame to 128 (a 32-frame pass) and the task dies
    /// at the end of the third pass.
    #[test]
    fn metallic_shine_is_three_sweeps() {
        let frames = spawn_end_frame(r#"["createvisualtask","AnimTask_MetallicShine",2,0,0,0,0]"#);
        assert_eq!(frames, 101, "three sweeps including BG1 upload, clear and final poll");
    }

    /// AnimTask_BlendSpriteColor_Step2 (src/battle_anim_utility_funcs.c:184-215):
    /// AnimTask_BlendBattleAnimPalExclude and AnimTask_BlendParticle both
    /// enter through `StartBlendAnimSpriteColor`, so the already-ported
    /// delay + |args[3]-args[2]|*(delay+1) formula covers all three.
    #[test]
    fn blend_exclude_and_blend_particle_share_the_step2_formula() {
        // Delay 2 plus four intervals of 3 callbacks. The chained init
        // and RunTasks both execute in the creation frame.
        let exclude = spawn_end_frame(
            r#"["createvisualtask","AnimTask_BlendBattleAnimPalExclude",2,1,2,0,4,0]"#,
        );
        let particle =
            spawn_end_frame(r#"["createvisualtask","AnimTask_BlendParticle",2,1,2,0,4,0]"#);
        let ordinary = spawn_end_frame(r#"["createvisualtask","AnimTask_BlendBattleAnimPal",2,1,2,0,4,0]"#);
        assert_eq!((ordinary, exclude, particle), (15, 15, 15));
    }

    /// The runner's own clock (M866): a `duration`-carrying frame adds its
    /// scales once a frame until it lands, a `duration`-less one *sets* them,
    /// and `AFFINEANIMCMD_JUMP(0)` sends the cursor back to the top.
    ///
    /// The droplet's table (`sAffineAnim_AcidPoisonDroplet`,
    /// src/battle_anim_poison.c:129-134) is the smallest real one:
    /// `FRAME(-0x10, +0x10, 0, 6)`, `FRAME(+0x10, -0x10, 0, 6)`, `JUMP(0)`.
    /// From 0x100/0x100 the first frame walks the scales down to 0x0A0/0x160
    /// and the jump restarts them, so the wobble is ±0x60 around 1:1.
    #[test]
    fn affine_anim_frames_add_and_jump_restarts() {
        use firered_data::move_anim_gfx::AffineOp;
        let table = vec![
            AffineOp::Frame { x: -0x10, y: 0x10, rot: 0, dur: 6 },
            AffineOp::Frame { x: 0x10, y: -0x10, rot: 0, dur: 6 },
            AffineOp::Jump { target: 0 },
        ];
        let mut anim = AffineAnim::new(table.clone());
        anim.tick(); // BeginAffineAnim: the first frame is applied on the spot
        assert_eq!((anim.x_scale, anim.y_scale), (0xF0, 0x110), "one step in");
        assert_eq!(anim.delay, 5, "a duration-6 frame arms 6 - 1 delay frames");
        anim.tick();
        assert_eq!((anim.x_scale, anim.y_scale), (0xE0, 0x120), "one step a frame");
        // The frame's six applications (one at the apply, five in the delay)
        // leave it at 0xA0/0x160; the next tick moves to the second frame,
        // which walks back up, and the jump restarts the first from wherever
        // the second left it — the ROM's accumulate-then-jump behaviour.
        let mut steps = Vec::new();
        for _ in 0..40 {
            anim.tick();
            steps.push((anim.x_scale, anim.y_scale, anim.ended));
        }
        assert!(steps.contains(&(0xA0, 0x160, false)), "frame 0's last step");
        assert!(steps.iter().any(|(x, _, _)| *x == 0x100), "it crosses 1:1 again");
        assert!(!anim.ended, "a jump never ends the table");
    }

    /// The droplet's own table, straight out of the shipped assets: from 1:1
    /// the first frame walks the scales one step a frame, the second walks
    /// them back, and `JUMP(0)` restarts the first from wherever the second
    /// left it — the ±0x10-a-step wobble the ROM's Water Gun droplets carry
    /// across the whole flight (M866: the oracle scene's frame is one of
    /// these; the matrix it feeds is `sprite_matrix`).
    #[test]
    fn droplet_affine_table_wobbles_the_scales() {
        let gfx = firered_data::move_anim_gfx::MoveAnimGfx::shared();
        let table = gfx
            .template("gWaterGunDropletSpriteTemplate")
            .and_then(|t| t.affine.as_ref())
            .expect("the droplet's affine table")
            .variants[0]
            .clone();
        let mut anim = AffineAnim::new(table);
        let mut seq = Vec::new();
        for _ in 0..25 {
            anim.tick();
            seq.push((anim.x_scale, anim.y_scale));
        }
        assert_eq!(seq[0], (0xF0, 0x110), "the first frame's own step");
        assert_eq!(seq[5], (0xA0, 0x160), "its sixth step is the last");
        assert_eq!(seq[11], (0x100, 0x100), "the second frame walks back to 1:1");
        assert_eq!(seq[12], (0xF0, 0x110), "and the jump restarts it");
        assert!(
            seq.iter().all(|(x, y)| *x + *y == 0x200),
            "the wobble only ever trades the two axes"
        );
        assert!(!anim.ended, "the table has no end command");
    }

    /// `duration == 0` means *absolute* (src/sprite.c:1327-1340): the frame
    /// sets the scales outright instead of adding to them.
    #[test]
    fn affine_anim_zero_duration_sets_the_scales() {
        use firered_data::move_anim_gfx::AffineOp;
        let table = vec![
            AffineOp::Frame { x: 0x180, y: 0x180, rot: 0, dur: 20 },
            AffineOp::Frame { x: 0x80, y: 0x80, rot: 0, dur: 0 },
            AffineOp::End,
        ];
        let mut anim = AffineAnim::new(table);
        anim.tick();
        assert_eq!((anim.x_scale, anim.y_scale), (0x280, 0x280), "the first adds");
        // Twenty applications later the cursor reaches the zero-duration
        // frame, which *sets* the scales outright; the End behind it stops
        // the table on the following step.
        for _ in 0..20 {
            anim.tick();
        }
        assert_eq!((anim.x_scale, anim.y_scale), (0x80, 0x80), "absolute");
        anim.tick();
        assert!(anim.ended, "the end command stops it");
    }

    /// `sprite_matrix` is the OAM matrix the renderer samples through: 1:1 at
    /// rest (`0x100, 0, 0, 0x100` in 8.8), with the scales divided out through
    /// `ConvertScaleParam` and the rotation's own quarter-turn.
    #[test]
    fn affine_matrix_converts_scales_and_rotation() {
        use firered_data::move_anim_gfx::AffineOp;
        let table = vec![AffineOp::Frame { x: 0x200, y: 0x200, rot: 64, dur: 0 }];
        let mut anim = AffineAnim::new(table);
        // `BeginAffineAnim` applies frame 0 on the spot.
        anim.tick();
        let (a, b, c, d) = anim.matrix();
        // A scale of 0x200 is half size: `0x10000 / 0x200 = 0x80`.
        assert_eq!((a, d), (0, 0), "a quarter turn swaps the axes");
        assert_eq!(b, -0x80);
        assert_eq!(c, 0x80);

        // Blaze Kick shrinks the scale by eight per callback. Rounding
        // the sine to Q14 first would give 324 at this angle.
        anim.x_scale = 112;
        anim.y_scale = 112;
        anim.rotation = 360 << 8;
        assert_eq!(anim.matrix(), (-486, -325, 325, -486));
    }

    /// The droplet template's own table is the shared one the ROM's Water Gun
    /// and Acid sprites both point at (`gAffineAnims_Droplet`), and the
    /// templates with the dummy table answer `None`.
    #[test]
    fn droplet_templates_carry_the_shared_affine_table() {
        let gfx = firered_data::move_anim_gfx::MoveAnimGfx::shared();
        for name in ["gWaterGunDropletSpriteTemplate", "gAcidPoisonDropletSpriteTemplate"] {
            let t = gfx.template(name).unwrap_or_else(|| panic!("{name} missing"));
            let a = t.affine.as_ref().unwrap_or_else(|| panic!("{name}: no affine"));
            assert_eq!(a.table, "gAffineAnims_Droplet");
            assert_eq!(a.variants[0].len(), 3, "two frames and the jump");
        }
        let plain = gfx.template("gTauntFingerSpriteTemplate").expect("taunt finger");
        assert!(plain.affine.is_none(), "the dummy table is not an animation");
    }

    /// sGrowAndShrinkAffineAnimCmds (src/battle_anim_effects_2.c:533-539):
    /// 12 + 24 + 12 frames of affine anim, destroyed by the end-observing
    /// RunAffineAnimFromTaskData step.
    #[test]
    fn grow_and_shrink_runs_its_affine_table() {
        let frames = spawn_end_frame(r#"["createvisualtask","AnimTask_GrowAndShrink",2]"#);
        assert_eq!(frames, 50, "48 deltas, the END callback, then the script poll");
    }

    /// sDeepInhaleAffineAnimCmds (src/battle_anim_effects_3.c:768-776):
    /// 4 + 16 + 4 + 24 + 16 frames, then the end-observing step.
    #[test]
    fn deep_inhale_runs_its_affine_table() {
        let frames = spawn_end_frame(r#"["createvisualtask","AnimTask_DeepInhale",2,0]"#);
        assert_eq!(frames, 66, "first affine step runs on creation, then END and the script poll");
    }

    /// AnimTask_StretchTargetUp (src/battle_anim_effects_2.c): the first step
    /// prepares sAffineAnims_StretchBattlerUp (10 + 10 frames), the ones
    /// after it run the anim out.
    #[test]
    fn stretch_target_up_runs_its_affine_table() {
        let frames = spawn_end_frame(r#"["createvisualtask","AnimTask_StretchTargetUp",2]"#);
        assert_eq!(frames, 22, "CB1 prepares the task, CB2 runs the first of 20 scale frames, then END and the script poll");
    }

    /// AnimTask_WindUpLunge_Step1/Step2 (src/battle_anim_mon_movement.c:579-620):
    /// args[3] wind-up frames, then args[4] held frames, then args[6] lunge
    /// frames.
    #[test]
    fn wind_up_lunge_sums_its_three_legs() {
        let legs_3_4_6 = spawn_end_frame(
            r#"["createvisualtask","AnimTask_WindUpLunge",2,0,1,2,3,4,5,6]"#,
        );
        let held_only = spawn_end_frame(
            r#"["createvisualtask","AnimTask_WindUpLunge",2,0,1,2,10,0,0,7]"#,
        );
        assert_eq!((legs_3_4_6, held_only), (14, 18));
    }

    /// AnimTask_PainSplitMovement (src/battle_anim_effects_3.c:2914-2969):
    /// The first movement runs on the spawn frame, the 13th releases it.
    #[test]
    fn pain_split_movement_counts_to_thirteen() {
        let frames =
            spawn_end_frame(r#"["createvisualtask","AnimTask_PainSplitMovement",2,0,0]"#);
        assert_eq!(frames, 14, "13 counted callbacks and the poll frame");
    }

    /// StartMonScrollingBgMask / UpdateMonScrollingBgMask
    /// (src/battle_anim_utility_funcs.c:729-830) as AnimTask_StatusClearedEffect
    /// calls it: numFadeSteps 10, fadeStepDelay 2, duration 30 — three frames
    /// per fade step up (30), the 30-frame hold, three per step down (30).
    #[test]
    fn status_cleared_effect_runs_the_scrolling_mask() {
        let frames =
            spawn_end_frame(r#"["createvisualtask","AnimTask_StatusClearedEffect",2,0]"#);
        assert_eq!(frames, 95, "BG1 upload, 90 task updates, VRAM clear, then the visual gate");
    }

    /// AnimTask_MoveSeismicTossBg (src/battle_anim_rock.c): data[0] counts to
    /// 120 before the task toggles the bg mode back and dies.
    #[test]
    fn move_seismic_toss_bg_counts_to_120() {
        let frames = spawn_end_frame(r#"["createvisualtask","AnimTask_MoveSeismicTossBg",2]"#);
        // One scroll during initialization and one on the same frame's
        // RunTasks callback. The BPRE trace goes from 2 to 120, then exits.
        assert_eq!(frames, 121, "121 scrolls including both birth steps, then the poll");
    }

    /// AnimTask_ShakeTargetInPattern (src/battle_anim_fire.c:1254-1286):
    /// tShakeNum counts one shake per frame and the args[0]th destroys it.
    #[test]
    fn shake_target_in_pattern_is_args_driven() {
        let seven = spawn_end_frame(
            r#"["createvisualtask","AnimTask_ShakeTargetInPattern",2,7,3,0,0]"#,
        );
        let one =
            spawn_end_frame(r#"["createvisualtask","AnimTask_ShakeTargetInPattern",2,1,3,0,0]"#);
        // The script calls the initializer before the first RunTasks.
        // A one-step task can retire inside its creation command.
        assert_eq!((seven, one), (7, 1));
    }

    #[test]
    fn fire_blast_pans_the_ring_and_keeps_the_burst_in_the_same_sound_task() {
        let mut a = MoveAnim::new(MoveAnimsDb::shared(), "FIRE_BLAST", true, false, 0).unwrap();
        for frame in 1..=121 {
            a.tick();
            assert_eq!(a.sound_tasks.len(), usize::from((4..121).contains(&frame)), "frame {frame}");
        }
        let sounds: Vec<_> = a.sfx_log.iter().map(|s| (s.frame, s.song, s.pan)).collect();
        assert_eq!(sounds, [
            (4,137,-64), (15,137,-42), (26,137,-20), (37,137,2), (48,137,24),
            (59,137,46), (70,137,63), (81,137,63), (92,137,63), (103,137,63),
            (115,138,63), (121,138,63),
        ]);
    }

    #[test]
    fn eye_sparkles_start_after_the_background_upload() {
        for (name, first) in [("GLARE", 115), ("SCARY_FACE", 81)] {
            let mut a = MoveAnim::new(MoveAnimsDb::shared(), name, true, false, 0).unwrap();
            let mut ages = Vec::new();
            for frame in 1..=140 {
                a.tick();
                if let Some(sp) = a.displayed_sprites().find(|s| s.template == "gEyeSparkleSpriteTemplate") {
                    ages.push((frame, MoveAnim::sprite_image_age(sp)));
                }
            }
            let expected: Vec<_> = (0..20).map(|i| (first + i, 1 + i)).collect();
            assert_eq!(ages, expected, "{name}");
        }
    }

    #[test]
    fn thunder_reads_live_pattern_strength_before_the_oam_upload() {
        let mut a = MoveAnim::new(MoveAnimsDb::shared(), "THUNDER", true, false, 0).unwrap();
        let mut rng = firered_data::EncounterRng::from_native_state(0);
        a.native_main_cb2_shared(&mut rng);
        let mut offsets = Vec::new();
        for _ in 1..210 {
            a.native_main_callback_shared(&mut rng);
            a.native_main_cb2_shared(&mut rng);
            if (174..=190).contains(&a.frame) {
                offsets.push((a.frame, a.args[1], a.shakes[1][1], a.drawn_shakes[1][1]));
            }
        }
        assert_eq!(&offsets[3..14], &[
            (177, 3, 0, 0), (178, 3, 3, 3), (179, 3, 3, 0),
            (180, 3, 0, 3), (181, 257, 0, 3), (182, 257, 257, 0),
            (183, 257, 257, 0), (184, 2, 2, 1), (185, 2, 2, 1),
            (186, 2, 2, 2), (187, 2, 0, 2),
        ]);
    }

    /// The tasks whose decomp init does its side effect and then calls
    /// DestroyAnimVisualTask itself — the grayscale swap, the rainbow note
    /// palettes, the window reset, the palette-buffer copies, the screen
    /// invert — must not hold the animation for the 25-frame default.
    #[test]
    fn m571_instant_tasks_never_block() {
        for (name, operands) in [
            ("AnimTask_SetGrayscaleOrOriginalPal", "2,0,0"),
            ("AnimTask_MusicNotesRainbowBlend", "2"),
            ("AnimTask_MusicNotesClearRainbowBlend", "2"),
            ("AnimTask_RemoveSpotlight", "2"),
            ("AnimTask_SetAllNonAttackersInvisiblity", "2,0"),
            ("AnimTask_CopyPalUnfadedFromBackup", "2,0,0"),
            ("AnimTask_InvertScreenColor", "2,0,0,0"),
            ("AnimTask_AllocBackupPalBuffer", "2"),
            ("AnimTask_FreeBackupPalBuffer", "2"),
            ("AnimTask_FreeMusicNotesPals", "2"),
        ] {
            let got = spawn_end_frame(&format!(r#"["createvisualtask","{name}",{operands}]"#));
            assert_eq!(got, 1, "{name} must be gone on its spawn frame");
        }
    }

    /// M572 anchor model: the battler sprites carry sBattlerCoords' centres
    /// ((72, 80) for the player's left slot, (176, 40) for the enemy's) and
    /// a 64x64 OAM's centre-to-corner vector, and the script-side ids map
    /// onto them through the battle's sides.
    #[test]
    fn battler_anchors_carry_the_script_sides() {
        let d = db(r#"{"E":[["end"]]}"#);
        // Player attacks: ANIM_ATTACKER is the player, ANIM_TARGET the foe.
        let a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        assert_eq!((a.anchor(ANIM_ATTACKER).coord_x(), a.anchor(ANIM_ATTACKER).coord_y()), (72, 80));
        assert_eq!((a.anchor(ANIM_TARGET).coord_x(), a.anchor(ANIM_TARGET).coord_y()), (176, 40));
        // The player's back pic sits eight pixels lower (a3 TRUE) and is
        // clamped to 104; the enemy's front pic is not.
        assert_eq!(a.anchor(ANIM_ATTACKER).pic_offset_y(true), 88);
        assert_eq!(a.anchor(ANIM_TARGET).pic_offset_y(false), 40);
        assert_eq!(a.anchor(ANIM_ATTACKER).pic_top_y(), 80 - 32);
        // The enemy attacks: the same two sprites, swapped roles.
        let b = MoveAnim::new(&d, "TEST", false, true, 0).unwrap();
        assert_eq!(b.anchor(ANIM_ATTACKER).coord_x(), 176);
        assert_eq!(b.anchor(ANIM_TARGET).coord_x(), 72);
        // GetBattlerSpriteFinal_Y's clamp.
        let mut c = MoveAnim::new(&d, "TEST", false, true, 0).unwrap();
        c.battlers[1].y = 120;
        assert_eq!(c.anchor(ANIM_ATTACKER).pic_offset_y(false), 104);
    }

    /// Self-targeted moves use the caster's actual picture, not the opposing
    /// battler's species or front/back orientation.
    #[test]
    fn picture_geometry_follows_actual_target_side() {
        let d = db(r#"{"E":[["end"]]}"#);
        for attacker_player in [false, true] {
            for target_player in [false, true] {
                let mut a = MoveAnim::new(&d, "TEST", attacker_player, target_player, 0).unwrap();
                a.species = ["CHARMANDER".into(), "ONIX".into()];
                for (role, player) in [(ANIM_ATTACKER, attacker_player), (ANIM_TARGET, target_player)] {
                    let species = if player { "CHARMANDER" } else { "ONIX" };
                    let c = firered_data::battle_bg::mon_coords(species).0;
                    let size = if player { (c.back_w as i32, c.back_h as i32) }
                               else { (c.front_w as i32, c.front_h as i32) };
                    assert_eq!(a.mon_pic_size_side(role), size);
                    assert_eq!(a.pic_offset_y_side(role), a.anchor(role).pic_offset_y_of(species, player));
                }
                if attacker_player == target_player {
                    assert_eq!(a.pic_offset_y_side(ANIM_ATTACKER), a.pic_offset_y_side(ANIM_TARGET));
                    assert_eq!(a.mon_pic_size_side(ANIM_ATTACKER), a.mon_pic_size_side(ANIM_TARGET));
                }
            }
        }
    }

    #[test]
    fn doubles_anchors_cover_all_participants_and_same_side_targets() {
        let d = db(r#"{"E":[["createsprite","gBasicHitSplatSpriteTemplate",1,2,0,0,1,2],["waitforvisualfinish"],["end"]]}"#);
        let names = ["CHARMANDER", "ONIX", "SQUIRTLE", "PIDGEY"];
        let centers = [(32,80), (200,40), (90,88), (152,32)];
        for attacker in 0..4 {
            for target in 0..4 {
                let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
                a.configure_doubles(attacker, target, names.map(str::to_string)).unwrap();
                for (role, index) in [(ANIM_ATTACKER,attacker),(ANIM_TARGET,target)] {
                    let anchor = a.anchor(role);
                    assert_eq!((anchor.x,anchor.y), centers[index]);
                    assert_eq!(a.pic_offset_y_side(role), anchor.pic_offset_y_of(names[index], index%2==0));
                    let c = firered_data::battle_bg::mon_coords(names[index]).0;
                    assert_eq!(a.mon_pic_size_side(role), if index%2==0 {
                        (c.back_w as i32,c.back_h as i32)
                    } else { (c.front_w as i32,c.front_h as i32) });
                }
                a.tick();
                assert_eq!(a.sprites().len(),1);
                assert_eq!(a.sprites()[0].side,ANIM_TARGET);
                assert!(a.configure_doubles(0,1,names.map(str::to_string)).is_err());
                run(&mut a,600);
                assert!(a.is_done());
                assert!(a.sprites().is_empty());
            }
        }
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        assert!(a.configure_doubles(4,0,names.map(str::to_string)).is_err());
        assert!(a.double_participants.is_none());
    }

    #[test]
    fn doubles_target_shake_moves_only_the_selected_partner() {
        let d = db(r#"{"E":[["createvisualtask","AnimTask_ShakeMon",2,1,3,0,10,1],["waitforvisualfinish"],["end"]]}"#);
        let mut a = MoveAnim::new(&d,"TEST",true,true,0).unwrap();
        a.configure_doubles(0,2,["CHARMANDER","ONIX","SQUIRTLE","PIDGEY"].map(str::to_string)).unwrap();
        assert_eq!(a.shake_slot(ShakeKind::Mon2,5),Some(2));
        assert_eq!(a.shake_slot(ShakeKind::Mon2,7),Some(3));
        assert_eq!(a.shake_slot(ShakeKind::Mon2,2),Some(2));
        assert_eq!(a.shake_slot(ShakeKind::Mon2,3),Some(0));
        let mut moved = false;
        let mut upload = [0, 0];
        for frame in 0..100 {
            let before_tasks = if frame == 0 { [3, 0] } else { a.shakes[2] };
            a.tick();
            assert_eq!(a.drawn_battler_offset(2), (upload[0], upload[1]));
            upload = before_tasks;
            for other in [0,1,3] { assert_eq!(a.drawn_battler_offset(other),(0,0)); }
            assert_eq!(a.drawn_battler_offset(4),(0,0));
            moved |= a.shakes[2] != [0,0];
            for other in [0,1,3] { assert_eq!(a.shakes[other],[0,0]); }
            if a.is_done() { break; }
        }
        assert!(moved);
        assert!(a.is_done());
        assert_eq!(a.shakes,[[0,0];4]);
    }

    /// M572 / AnimTask_SlideOffScreen (battle_anim_mon_movement.c:626-672):
    /// args[0]'s battler slides args[1] px a frame and the task dies once its
    /// sprite passes DISPLAY_WIDTH + 32.  The foe starts on x = 176, so two
    /// px a frame needs 49 steps.
    #[test]
    fn slide_off_screen_walks_the_target_off() {
        let frames = spawn_end_frame(r#"["createvisualtask","AnimTask_SlideOffScreen",2,1,2]"#);
        assert_eq!(frames, 50, "49 steps starting on creation and a script poll");
        // The player's own slot (x = 72) sliding the other way needs 27
        // steps: 72 - 4*27 = -36 < -32.
        let frames = spawn_end_frame(r#"["createvisualtask","AnimTask_SlideOffScreen",2,0,-4]"#);
        assert_eq!(frames, 28, "27 steps starting on creation and a script poll");
    }

    /// The partner cases need a visible partner and anything else is
    /// invalid: both destroy the task inside the init, so nothing queues.
    #[test]
    fn slide_off_screen_ignores_the_partner_cases() {
        for which in [2, 3, 7] {
            let got = spawn_end_frame(&format!(
                r#"["createvisualtask","AnimTask_SlideOffScreen",2,{which},2]"#
            ));
            assert_eq!(got, 1, "args[0]={which} must not block");
        }
    }

    /// M572 / AnimWavyMusicNotes (battle_anim_effects_1.c:5336-5410): the
    /// note flies from the attacker's anchor (72, 88) at CalcVelocity's
    /// fixed 40 sixteenths a frame and dies once it passes x = 256.
    #[test]
    fn wavy_music_note_lives_until_it_leaves_the_screen() {
        let frames = spawn_end_frame(
            r#"["createsprite","gWavyMusicNotesSpriteTemplate",1,2,7,1,0]"#,
        );
        assert_eq!(frames, 76, "x = (72 << 4) + 40n > 256 << 4 at n = 74, + the poll frame");
    }

    /// M857 / AnimTranslateStinger (battle_anim_bug.c:350-388): Poison Sting's
    /// needle is placed on the *attacker's* anchor — the script's ANIM_TARGET
    /// operand only picks the subpriority — aimed at the target's centre plus
    /// its own args[2]/args[3], rotated onto that line, and flown there over
    /// args[4] callbacks of `StartAnimLinearTranslation`.
    #[test]
    fn poison_stings_needle_flies_from_the_attacker_to_the_target() {
        let d = db(r#"{"E":[["createsprite","gLinearStingerSpriteTemplate",1,2,20,0,-8,0,20],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        // The scene's own battle: a Lv5 CHARMANDER against the rival's
        // SQUIRTLE, whose picture offsets place the anchors at (72, 98) and
        // (176, 52) — the two coordinates the ROM's own needle dump carries.
        a.species[0] = "CHARMANDER".into(); a.species[1] = "SQUIRTLE".into();
        let mut path = Vec::new();
        for _ in 0..25 {
            a.tick();
            path.push(a.sprites().first().map(|sp| {
                (sp.x, sp.y, MoveAnim::offset(sp), MoveAnim::sprite_rot(sp), sp.anchor_override)
            }));
        }
        assert!(!a.spawn_log[0].default_lifetime, "the audit must see a ported callback");
        let up = path[0].unwrap();
        assert_eq!((up.0, up.1), (20, 0));
        assert_eq!(up.4, Some(ANIM_ATTACKER), "the script flags ANIM_TARGET");
        assert_eq!(up.2, (3, -2), "972/589 in 8.8, floored, on the chained call");
        // The rotation the hardware reads is `rot >> 8` — 0xD6 is 300.9°, and
        // the needle's own art (a vertical 2x14 bar) then points along the
        // flight vector (76, -46).
        assert_eq!(up.3.map(|r| r >> 8), Some(0xD6));
        // The whole flight is the ROM's own needle dump, frame for frame
        // (tools/mgba/stinger_probe.lua: x2/y2 of ANIM_TAG_NEEDLE in
        // gSprites, frames 24205-24225 of the docs/regression-m857 run), and
        // it ends with the swap frame the stored callback costs.
        assert_eq!(
            path[..21].iter().map(|p| p.unwrap().2).collect::<Vec<_>>(),
            [
                (3, -2), (7, -4), (11, -6), (15, -9), (18, -11), (22, -13),
                (26, -16), (30, -18), (34, -20), (37, -23), (41, -25), (45, -27),
                (49, -29), (53, -32), (56, -34), (60, -36), (64, -39), (68, -41),
                (72, -43), (75, -46), (75, -46)
            ]
        );
        assert!(path[21].is_none(), "destroyed on the twenty-second call");
        assert_eq!(spawn_end_frame(
            r#"["createsprite","gLinearStingerSpriteTemplate",1,2,20,0,-8,0,20]"#), 23);
    }

    /// M857 / AnimWaterGunDroplet (battle_anim_water.c:769-777): the droplet
    /// starts on the *target* (its init is `InitSpritePosToAnimTarget`, which
    /// keeps CreateSprite's own coordinates) and falls to `args[2]`/`args[4]`
    /// away — the decomp reads data[4] twice, so Water Gun's three droplets
    /// carry their duration as the y offset as well.
    #[test]
    fn water_gun_droplets_fall_from_the_target() {
        let d = db(r#"{"E":[["createsprite","gWaterGunDropletSpriteTemplate",0,2,0,-15,0,15,55],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut path = Vec::new();
        for _ in 0..60 {
            a.tick();
            path.push(a.sprites().first().map(|sp| {
                (sp.x, sp.y, MoveAnim::offset(sp), sp.anchor_override)
            }));
        }
        assert!(!a.spawn_log[0].default_lifetime);
        let up = path[0].unwrap();
        // The target's centre (176, 40) with args[0]/args[1] on top; the
        // createsprite flags the attacker, the callback overrules it.
        assert_eq!((up.0, up.1), (0, -15));
        assert_eq!(up.3, Some(ANIM_TARGET));
        // 256 in 8.8 a frame: one pixel down a call for each of the 55 the
        // speed names, then the swap frame the stored callback costs.
        assert_eq!(up.2, (0, 1));
        assert_eq!(path[9].unwrap().2, (0, 10));
        assert_eq!(path[53].unwrap().2, (0, 54));
        assert_eq!(path[54].unwrap().2, (0, 55), "the args[4]th call arrives");
        assert_eq!(path[55].unwrap().2, (0, 55), "the swap frame holds it");
        assert!(path[56].is_none(), "…and the next call destroys it");
        assert_eq!(spawn_end_frame(
            r#"["createsprite","gWaterGunDropletSpriteTemplate",0,2,0,-15,0,15,55]"#), 58);
    }

    /// M870 / AnimJumpKick → AnimSlideHandOrFootToTarget → AnimTravelDiagonally
    /// (battle_anim_fight.c:428-436, :416-426, battle_anim_mons.c:1482-1510):
    /// JUMP KICK's hand/foot sits on args[5]'s battler — the script names the
    /// *target*, whatever the createsprite's own anim_battler byte says — and
    /// flies to that same battler's anchor over args[4] callbacks.
    /// `AnimTravelDiagonally` runs its init twice (:1496-1506), so args[0]/
    /// args[1] land twice, and args[6] is zeroed before the flight so both
    /// calls take the `respectMonPicOffsets = TRUE` arm.
    #[test]
    fn jump_kicks_hand_and_foot_flies_onto_the_target() {
        let d = db(r#"{"E":[["createsprite","gJumpKickSpriteTemplate",0,2,-16,8,0,0,10,1,1,1],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut path = Vec::new();
        for _ in 0..13 {
            a.tick();
            path.push(a.sprites().first().map(|sp| {
                (sp.x, sp.y, MoveAnim::offset(sp), sp.variant, sp.anchor_override)
            }));
        }
        assert!(!a.spawn_log[0].default_lifetime, "the audit must see a ported callback");
        let up = path[0].unwrap();
        // The target's own origin, args[0]/args[1] twice: x = 2 * -16 (the
        // attacker stands left of the target, so the offset keeps its sign)
        // and y = 2 * 8.
        assert_eq!((up.0, up.1), (-32, 16));
        assert_eq!(up.3, 1, "StartSpriteAnim(args[6]) — the foot's frame");
        assert_eq!(up.4, Some(ANIM_TARGET), "args[5] parks it on the target");
        // |32| << 8 / 10 = 819 and |16| << 8 / 10 = 409 a call (the y one's
        // low bit carries its sign), floored by `>> 8` — the same 8.8
        // accumulator Poison Sting's needle uses, then the stored callback's
        // own swap frame.
        assert_eq!(
            path[..11].iter().map(|p| p.unwrap().2).collect::<Vec<_>>(),
            [(3, -1), (6, -3), (9, -4), (12, -6), (15, -7),
             (19, -9), (22, -11), (25, -12), (28, -14), (31, -15), (31, -15)]
        );
        assert!(path[11].is_none(), "destroyed on the twelfth call");
        assert_eq!(spawn_end_frame(
            r#"["createsprite","gJumpKickSpriteTemplate",0,2,-16,8,0,0,10,1,1,1]"#), 13);
    }

    /// M1028 / `gKarateChopSpriteTemplate` (battle_anim_fight.c:88-97): KARATE
    /// CHOP's template *is* `AnimSlideHandOrFootToTarget` — the callback
    /// `AnimJumpKick` forwards to — so KARATE CHOP's `createsprite` has to run
    /// the jump kick's machine with the chop's own args: anim frame 3 (the left
    /// hand), args[1] = 0 (no upward placement) and args[7] = 0 (no y-flip).
    /// The port used to fall through to `DEFAULT_SPRITE_LIFETIME`'s 24 frames,
    /// which is the whole of KARATE CHOP's +13 (M1026 §7.7).
    #[test]
    fn karate_chops_hand_is_the_jump_kick_machine_without_the_flip() {
        let spawn = r#"["createsprite","gKarateChopSpriteTemplate",0,2,-16,0,0,0,10,1,3,0]"#;
        let text = format!(
            r#"{{"moves":{{"TEST":{{"id":1,"entry":"E"}}}},"labels":{{"E":[{spawn},
                ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}}}"#
        );
        let d: MoveAnimsDb = serde_json::from_str(&text).expect("test db");
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut path = Vec::new();
        for _ in 0..13 {
            a.tick();
            path.push(a.sprites().first().map(|sp| {
                (sp.x, sp.y, MoveAnim::offset(sp), sp.variant, sp.anchor_override)
            }));
        }
        assert!(
            !a.spawn_log[0].default_lifetime,
            "the audit must see a ported callback"
        );
        let up = path[0].unwrap();
        // The target's own origin, args[0] twice: x = 2 * -16, and y = 2 * 0 —
        // the one argv the chop does not share with the jump kick.
        assert_eq!((up.0, up.1), (-32, 0));
        assert_eq!(up.3, 3, "StartSpriteAnim(args[6]) — the hand's frame");
        assert_eq!(up.4, Some(ANIM_TARGET), "args[5] parks it on the target");
        // args[2] = args[3] = 0, so the aim is the target's own X_2/Y_PIC_OFFSET
        // 32 px to the right: |32| << 8 / 10 = 818 a call, floored by `>> 8`,
        // then `LinearFlight::step`'s swap call and the destroy after it.
        assert_eq!(
            path[..11].iter().map(|p| p.unwrap().2).collect::<Vec<_>>(),
            [(3, 0), (6, 0), (9, 0), (12, 0), (15, 0),
             (19, 0), (22, 0), (25, 0), (28, 0), (31, 0), (31, 0)]
        );
        assert!(path[11].is_none(), "destroyed on the twelfth call");
        assert_eq!(
            spawn_end_frame(spawn),
            13,
            "eleven frames up — the ROM's chop sprite lives f7–f17 (M1026 §7.7) — + the poll frame"
        );
        // The enemy attacking mirrors args[0] the same way (SetAnimSpriteInitialXOffset
        // already flips a positive offset toward the other battler), and the chop's
        // args[7] = 0 keeps the *y* half of the jump kick's own flip off.
        let mut b = MoveAnim::new(&d, "TEST", false, true, 0).unwrap();
        b.tick();
        let foe = b.sprites().first().unwrap();
        assert_eq!((foe.x, foe.y), (32, 0));
    }

    /// M1028 / AnimCrossChopHand / `AnimCrossChopHand_Step`
    /// (battle_anim_fight.c:512-536): the hand is placed on the *target* (every
    /// anim sprite is created there, src/battle_anim.c:395-399), flies 20 px
    /// side-and-up over thirty calls, holds eleven, and then takes the
    /// eight-call flight across — `data[2] = x - x2` with `x += x2` first, i.e.
    /// from where it is to the mirror of its base, `-2 * x2`.  The second hand
    /// (args[2] != 0) goes the other way and is the OAM's hFlip.
    #[test]
    fn cross_chop_hands_sweep_out_hold_and_cross() {
        let spawn = r#"["createsprite","gCrossChopHandSpriteTemplate",0,2,0,0,0]"#;
        let text = format!(
            r#"{{"moves":{{"TEST":{{"id":1,"entry":"E"}}}},"labels":{{"E":[{spawn},
                ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}}}"#
        );
        let d: MoveAnimsDb = serde_json::from_str(&text).expect("test db");
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut path = Vec::new();
        for _ in 0..53 {
            a.tick();
            path.push(a.sprites().first().map(|sp| {
                let (ox, oy) = MoveAnim::offset(sp);
                // `AnimCrossChopHand_Step` moves the sprite's own base when it
                // lays the second leg (`x += x2`, then x2 = 0), so the position
                // on screen is the base plus the live offset, as the renderer
                // draws it.
                (sp.x as i32 + ox, sp.y as i32 + oy, sp.variant, sp.flip)
            }));
        }
        assert!(!a.spawn_log[0].default_lifetime);
        // The bare target's own origin for args[0] = args[1] = 0, on the left
        // hand's frame (the template's anim table starts at
        // `sAnims_HandsAndFeet[3]` and the callback never calls
        // `StartSpriteAnim`).
        assert_eq!(
            ((path[0].unwrap().0, path[0].unwrap().1), path[0].unwrap().2, path[0].unwrap().3),
            ((0, 0), 3, (false, false))
        );
        // `|20| << 8 / 30 = 170` a call, sign in bit 0 → 171 accumulating to
        // exactly -20 after the thirtieth call.
        assert_eq!((path[28].unwrap().0, path[28].unwrap().1), (-19, -19));
        assert_eq!(
            (path[29].unwrap().0, path[29].unwrap().1),
            (-20, -20),
            "the thirtieth call arrives"
        );
        assert_eq!(
            (path[30].unwrap().0, path[30].unwrap().1),
            (-20, -20),
            "the swap call holds it"
        );
        // Eleven held calls: ticks 32..42, the last of which lays the leg across
        // — `x += x2` moves the base 20 px over, so the *base* changes while the
        // position on screen does not.
        assert_eq!((path[40].unwrap().0, path[40].unwrap().1), (-20, -20));
        assert_eq!(
            (path[41].unwrap().0, path[41].unwrap().1),
            (-20, -20),
            "the eleventh hold call"
        );
        // `(40 << 8) / 8 = 1280` a call → exactly +40 over the eight, so the hand
        // ends 20 px past its base, on the far side of the mon.
        assert_eq!((path[42].unwrap().0, path[42].unwrap().1), (-15, -15));
        assert_eq!(
            (path[49].unwrap().0, path[49].unwrap().1),
            (20, 20),
            "the eighth call of the leg across"
        );
        assert_eq!(
            (path[50].unwrap().0, path[50].unwrap().1),
            (20, 20),
            "the second swap call"
        );
        assert!(path[51].is_none(), "destroyed on the fifty-second call");
        assert_eq!(spawn_end_frame(spawn), 53);
        // The right hand: 20 px the other way, hflipped, same lifetime.
        let right =
            r#"["createsprite","gCrossChopHandSpriteTemplate",0,2,0,0,1]"#;
        let text = format!(
            r#"{{"moves":{{"TEST":{{"id":1,"entry":"E"}}}},"labels":{{"E":[{right},
                ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}}}"#
        );
        let d: MoveAnimsDb = serde_json::from_str(&text).expect("test db");
        let mut b = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        for _ in 0..30 {
            b.tick();
        }
        let sp = b.sprites().first().unwrap();
        let (ox, oy) = MoveAnim::offset(sp);
        // The right hand goes the *other* way, and the ROM's own truncation is
        // asymmetric: `|20| << 8 / 30` is 170, kept even for a rightward flight
        // (`&= ~1`) but bumped to 171 with the sign bit for a leftward one, so
        // thirty calls land on +19 rather than +20.
        assert_eq!((sp.x as i32 + ox, sp.y as i32 + oy), (19, -20));
        assert_eq!((sp.variant, sp.flip), (3, (true, false)));
        assert_eq!(spawn_end_frame(right), 53);
    }

    /// M1028 / AnimFistOrFootRandomPos / `…_Step` (battle_anim_fight.c:457-510):
    /// the fist lands on args[0]'s battler — DOUBLE KICK's createsprite names
    /// the attacker while args[0] = 1 parks the fist on the target — somewhere
    /// inside that mon's picture, draws its frame from args[2], carries the hit
    /// splat it makes in data[7] (created with `CreateSprite`, so out of
    /// `gAnimVisualTaskCount`) and counts args[1] calls down before both go.
    #[test]
    fn fist_foot_random_pos_counts_down_on_its_battler() {
        let spawn = r#"["createsprite","gFistFootRandomPosSpriteTemplate",0,3,1,20,1]"#;
        let text = format!(
            r#"{{"moves":{{"TEST":{{"id":1,"entry":"E"}}}},"labels":{{"E":[{spawn},
                ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}}}"#
        );
        let d: MoveAnimsDb = serde_json::from_str(&text).expect("test db");
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut path = Vec::new();
        for _ in 0..22 {
            a.tick();
            path.push(
                a.sprites()
                    .first()
                    .map(|sp| (sp.x, sp.y, MoveAnim::offset(sp), sp.variant, sp.anchor_override)),
            );
        }
        assert!(!a.spawn_log[0].default_lifetime, "the audit must see a ported callback");
        let up = path[0].unwrap();
        assert_eq!(up.4, Some(ANIM_TARGET), "args[0] = 1 names the target");
        assert_eq!(up.3, 1, "StartSpriteAnim(args[2])");
        assert_eq!((up.0, up.1), (0, 0), "the mon's own X_2/Y_PIC_OFFSET");
        // No species in the test's anchors, so `mon_coords`' 64x64 default:
        // `Random() % 32` and `Random() % 16`, each signed by its own coin
        // flip, and the battler is the foe's — no -16 player-side nudge.
        assert!(up.2 .0.abs() < 32 && up.2 .1.abs() < 16, "{:?}", up.2);
        assert_eq!(path[18].unwrap().2, up.2, "the fist does not move");
        assert_eq!(path[19].unwrap().2, up.2);
        assert!(path[20].is_none(), "destroyed on the twenty-first call");
        assert!(a.sprites().is_empty());
        assert_eq!(spawn_end_frame(spawn), 22);
        // THRASH's own args: a ten-call fist at a random spot on the target.
        assert_eq!(
            spawn_end_frame(r#"["createsprite","gFistFootRandomPosSpriteTemplate",1,3,1,10,0]"#),
            12
        );
    }

    /// M1032 / AnimSlidingKick / `AnimSlidingKick_Step`
    /// (battle_anim_fight.c:547-577): LOW KICK's and ROLLING KICK's foot — the
    /// one sprite of this family that slides *itself* (`InitAnimLinearTranslation`
    /// over its own `x2`, not a battler's) while riding the target.  The port had
    /// no machine for this template at all, so the foot fell through to
    /// `DEFAULT_SPRITE_LIFETIME`'s 25 frames and held LOW KICK's
    /// `waitforvisualfinish` seven frames past the ROM's own foot (M1031 §6.1).
    #[test]
    fn sliding_kicks_foot_walks_itself_over_the_target() {
        // LOW KICK's own args: `createsprite …, ANIM_TARGET, 2, -24, 28, 40, 8, 160, 0`.
        let spawn = r#"["createsprite","gSlidingKickSpriteTemplate",1,2,-24,28,40,8,160,0]"#;
        let text = format!(
            r#"{{"moves":{{"TEST":{{"id":1,"entry":"E"}}}},"labels":{{"E":[{spawn},
                ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}}}"#
        );
        let d: MoveAnimsDb = serde_json::from_str(&text).expect("test db");
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut path = Vec::new();
        for _ in 0..13 {
            a.tick();
            path.push(a.sprites().first().map(|sp| {
                (sp.x, sp.y, MoveAnim::offset(sp), sp.variant, sp.anchor_override)
            }));
        }
        assert!(!a.spawn_log[0].default_lifetime, "the audit must see a ported callback");
        let up = path[0].unwrap();
        // The target's own origin plus args[0]/args[1] (`InitSpritePosToAnimTarget`'s
        // TRUE arm adds them to the X_2/Y_PIC_OFFSET the sprite was made on) and
        // the wide *foot* frame — the template's anims start at
        // `sAnims_HandsAndFeet[1]` (:147-152), not the fist.
        assert_eq!((up.0, up.1), (-24, 28));
        assert_eq!(up.3, 1, "the sheet's foot, not the fist");
        assert_eq!(up.4, Some(ANIM_TARGET), "the foot rides the target");
        // `|40| << 8 / 8 = 1280` a call, floored by `>> 8`: 5, 10 … 40.  The
        // ROM's own dump of its slot 18 reads exactly this on f7…f14 with
        // `data[0]` 7…0, `data[1]` 1280 and `data[7]` already at 160 on the
        // first frame — the creation frame carries the walk's first call, and
        // the destroy lands on the ninth (M1032 §1).  Amplitude is args[5] = 0
        // here, so `y2` never leaves 0.
        assert_eq!(
            path[..8].iter().map(|p| p.unwrap().2).collect::<Vec<_>>(),
            [(5, 0), (10, 0), (15, 0), (20, 0),
             (25, 0), (30, 0), (35, 0), (40, 0)]
        );
        assert!(path[8].is_none(), "destroyed on the ninth call (the ROM's f15)");
        assert_eq!(spawn_end_frame(spawn), 10, "eight frames up — the ROM's f7…f14, the poll one behind");
        // ROLLING KICK's args (48 px over ten calls) show the same walk's
        // truncation: `|48| << 8 / 10` is 1228, so the tenth call lands on 47
        // rather than 48 — `4 9 14 19 23 28 33 38 43 47`, the ROM's own slot 18
        // on f22…f31.
        let rolling = r#"["createsprite","gSlidingKickSpriteTemplate",0,2,-24,0,48,10,160,0]"#;
        let text = format!(
            r#"{{"moves":{{"TEST":{{"id":1,"entry":"E"}}}},"labels":{{"E":[{rolling},
                ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}}}"#
        );
        let d2: MoveAnimsDb = serde_json::from_str(&text).expect("test db");
        let mut b = MoveAnim::new(&d2, "TEST", true, false, 0).unwrap();
        let mut xs = Vec::new();
        let mut gone_at = None;
        for f in 0..13 {
            b.tick();
            match b.sprites().first() {
                Some(sp) => xs.push(MoveAnim::offset(sp).0),
                None => {
                    gone_at.get_or_insert(f);
                }
            }
        }
        assert_eq!(xs, vec![4, 9, 14, 19, 23, 28, 33, 38, 43, 47]);
        assert_eq!(gone_at, Some(10), "ten calls up, destroyed on the eleventh");
        assert_eq!(spawn_end_frame(rolling), 12);
        // A foe attacker negates args[2] (:552-553): the same 40 px walk runs
        // the other way, and `SetAnimSpriteInitialXOffset` already flips the
        // placement toward its target.
        let mut c = MoveAnim::new(&d, "TEST", false, true, 0).unwrap();
        let mut foe = Vec::new();
        for _ in 0..8 {
            c.tick();
            foe.push(c.sprites().first().map(|sp| MoveAnim::offset(sp)));
        }
        assert_eq!(foe[0].unwrap(), (-5, 0));
        assert_eq!(foe[7].unwrap(), (-40, 0));
        // Both scripts pass amplitude 0, so the wave itself is only visible
        // with a synthetic one: `y2 += Sin(data[7] >> 8, 160)` with the phase
        // stepping 160 a call — the creation frame's own call consumes phase 0
        // and leaves data[7] at 160, exactly as the ROM's dump reads.
        let wave = r#"["createsprite","gSlidingKickSpriteTemplate",1,2,-24,28,40,8,160,160]"#;
        let text = format!(
            r#"{{"moves":{{"TEST":{{"id":1,"entry":"E"}}}},"labels":{{"E":[{wave},
                ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}}}"#
        );
        let d3: MoveAnimsDb = serde_json::from_str(&text).expect("test db");
        let mut e = MoveAnim::new(&d3, "TEST", true, false, 0).unwrap();
        let mut ys = Vec::new();
        for _ in 0..8 {
            e.tick();
            ys.push(MoveAnim::offset(e.sprites().first().unwrap()).1);
        }
        // `(160 * 6) >> 8 = 3`, `(160 * 12) >> 8 = 7`, `(160 * 18) >> 8 = 11`,
        // `(160 * 25) >> 8 = 15` — the sine table's own quarter steps.
        assert_eq!(ys, vec![0, 0, 3, 3, 7, 11, 11, 15]);
    }

    /// M870 / AnimEndureEnergy (battle_anim_effects_1.c:4812-4840): ENDURE's
    /// spark sits on args[0]'s battler (`BATTLER_COORD_X`/`Y` + args[1]/
    /// args[2]) and rises while its 24-frame table runs: data[0] counts
    /// callbacks, resets once it passes args[3] and drops the base a pixel,
    /// and the sprite dies on the callback after the table's `ANIMCMD_END`.
    #[test]
    fn endure_sparks_rise_for_their_anim_table() {
        let d = db(r#"{"E":[["createsprite","gEndureEnergySpriteTemplate",0,2,0,-24,26,2],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut path = Vec::new();
        for _ in 0..27 {
            a.tick();
            path.push(a.sprites().first().map(|sp| {
                (sp.x, sp.y, MoveAnim::offset(sp), sp.anchor_override)
            }));
        }
        assert!(!a.spawn_log[0].default_lifetime, "the audit must see a ported callback");
        let up = path[0].unwrap();
        // The attacker is the player, so the spark hangs off its back
        // picture's origin: x = 72 - 24 and y = 88 - 96 + 26 (the 8 px the
        // back picture sits below the mon's own centre).
        assert_eq!((up.0, up.1), (-24, 18));
        assert_eq!(up.3, Some(ANIM_ATTACKER));
        assert_eq!(up.2, (0, -1), "creation runs the first rise callback");
        // Four pixels every three callbacks — 1, 2, then the reset's 1.
        let rise: Vec<i32> = path[..24].iter().map(|p| p.unwrap().2 .1).collect();
        assert_eq!(
            rise,
            [-1, -3, -4, -5, -7, -8, -9, -11, -12, -13, -15, -16, -17, -19, -20,
             -21, -23, -24, -25, -27, -28, -29, -31, -32]
        );
        assert!(path[24].is_none(), "the table ran for exactly 24 updates");
        assert_eq!(spawn_end_frame(
            r#"["createsprite","gEndureEnergySpriteTemplate",0,2,0,-24,26,2]"#), 26);
    }

    /// M870 / SlideMonToOffsetAndBack (battle_anim_mon_movement.c:529-566):
    /// SKULL BASH's setup slides a *battler* — here the attacker's own mon —
    /// by args[1] over args[4] callbacks through
    /// `TranslateSpriteLinearByIdFixedPoint`, spends one more callback on the
    /// stored-callback swap, and snaps the mon's sub-pixel back to zero in
    /// `SlideMonToOffsetAndBack_End` only when args[5] asks for it.
    #[test]
    fn skull_bashes_setup_slides_the_attacker_and_back() {
        // The script's own pair: out to -24 (no snap back — the offset is
        // kept), then the +24 leg whose args[5] = 1 does snap it to zero.
        let d = db(r#"{"E":[["createsprite","gSlideMonToOffsetAndBackSpriteTemplate",0,2,0,-24,0,0,10,0],
                              ["waitforvisualfinish"],["delay",4],
                              ["createsprite","gSlideMonToOffsetAndBackSpriteTemplate",0,2,0,24,0,0,10,1],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut xs = Vec::new();
        for _ in 0..40 {
            a.tick();
            // mon_sprite_offsets is (enemy, player); the attacker is the
            // player here, so the third field is the mon that slides.
            xs.push(a.mon_sprite_offsets().2);
        }
        assert_eq!(a.spawn_log.len(), 2);
        assert!(a.spawn_log.iter().all(|s| !s.default_lifetime));
        // The ROM's own arithmetic: (-24 << 8) / 10 = -614 a callback, so the
        // accumulator walks 6140 down and `>> 8` floors to -24 — then the
        // swap frame holds it and args[5] = 0 leaves it there.  The first of
        // them is the creation frame's own call (M1031 §1: the ROM's dump
        // carries the first write on the frame the sprite is made).
        assert_eq!(
            &xs[..13],
            &[-3, -5, -8, -10, -12, -15, -17, -20, -22, -24, -24, -24, -24]
        );
        // The second leg re-seeds its accumulator from the *pixel* offset the
        // first left (the ROM's own `data[3] = x2 << 8`, :553-554), so
        // -24 << 8 = -6144 with +614 a callback lands on -4 — `>> 8` floors
        // that to -1, and `SlideMonToOffsetAndBack_End` is what puts the tail
        // pixel back.
        let s = xs
            .iter()
            .enumerate()
            .skip(13)
            .find(|(_, v)| **v > -24)
            .map(|(i, _)| i)
            .expect("the +24 leg runs");
        assert_eq!(&xs[s..s + 10], &[-22, -20, -17, -15, -13, -10, -8, -5, -3, -1]);
        assert_eq!(xs[s + 10], -1, "the swap frame holds it");
        assert_eq!(xs[s + 11], 0, "…and the end call snaps the sub-pixel back");

        // A leg that cannot land exactly on args[1] — (100 << 8) / 7 = 3657 a
        // callback, 25599 after the seventh — ends on 99, and that is the
        // frame SlideMonToOffsetAndBack_End puts back to 0.
        let d = db(r#"{"E":[["createsprite","gSlideMonToOffsetAndBackSpriteTemplate",0,2,0,100,0,0,7,1],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut b = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut ys = Vec::new();
        for _ in 0..12 {
            b.tick();
            ys.push(b.mon_sprite_offsets().2);
        }
        assert_eq!(&ys[..8], &[14, 28, 42, 57, 71, 85, 99, 99]);
        assert_eq!(ys[8], 0, "the end call snaps the sub-pixel back");
        assert_eq!(spawn_end_frame(
            r#"["createsprite","gSlideMonToOffsetAndBackSpriteTemplate",0,2,0,100,0,0,7,1]"#), 10);
    }

    /// M857 / AnimThrowProjectile (battle_anim_mons.c:1463-1480): Water Gun's
    /// projectile leaves the attacker for the target's centre over args[4]
    /// frames, riding `TranslateAnimHorizontalArc`'s sine of args[5] (negative
    /// arcs upward).
    #[test]
    fn water_guns_projectile_arcs_to_the_target() {
        let d = db(r#"{"E":[["createsprite","gWaterGunProjectileSpriteTemplate",0,2,20,0,0,0,40,-25],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut path = Vec::new();
        for _ in 0..45 {
            a.tick();
            path.push(a.sprites().first().map(|sp| (sp.x, sp.y, MoveAnim::offset(sp))));
        }
        assert!(!a.spawn_log[0].default_lifetime);
        let up = path[0].unwrap();
        assert_eq!((up.0, up.1), (20, 0), "the attacker's anchor, 20px right");
        // 537/307 in 8.8 a call, and the arc's first sine already pulls two
        // more pixels up (data[7] = 819 -> index 3 of the ROM's table).
        assert_eq!(up.2, (2, -3));
        assert_eq!(path[1].unwrap().2, (4, -6));
        // Twenty calls in the angle passes the sine's quarter turn: the arc
        // peaks at args[5] = -25px over the linear path.
        assert_eq!(path[19].unwrap().2.1, -25 + -23);
        assert!(path[40].is_none(), "destroyed on the forty-first call");
        assert_eq!(spawn_end_frame(
            r#"["createsprite","gWaterGunProjectileSpriteTemplate",0,2,20,0,0,0,40,-25]"#), 42);
    }

    /// The M571 regression: with the note sprites modelled, GRASS_WHISTLE's
    /// twelve notes hold the animation to 163 frames (the instant rainbow
    /// tasks alone had left it at 114 while the notes' 25-frame default
    /// could not reach the ROM's 220).
    ///
    /// M875: 180 now — the script's *closing* fade-back
    /// (`createsprite gSimplePaletteBlendSpriteTemplate … F_PAL_BG, 4, 4, 0`)
    /// used to be ignored (the port only began a fade when the singleton had
    /// never been used, so the reverse blend found the slot filled and the
    /// sprite that bound to it died at once); with the singleton modelled the
    /// way `BeginNormalPaletteFade` works — a begin is a no-op only while a
    /// fade is *active* — the close runs and `waitforvisualfinish` waits it
    /// out, which is what the ROM's own script does.
    ///
    /// M1026: 219 now.  The script's `panse 224` is `SE_M_GRASSWHISTLE`, whose
    /// *sequence* is 200 frames long (the WAV stops at 1.56 s = 94); the old
    /// waveform-length model left the animation at 180 and this test passed
    /// against the model rather than the ROM (M876 §5 listed "180 / 真机 220").
    ///
    /// M1036: 220 — the ROM's own number.  The closing `waitforvisualfinish`
    /// reads its counters as of the frame before it ran (M1035, the gate patch
    /// this片 landed), which is exactly the frame the old port was short.
    #[test]
    fn grass_whistle_runs_its_notes_out() {
        let db = MoveAnimsDb::shared();
        let mut anim = MoveAnim::new(db, "GRASS_WHISTLE", true, false, 0).unwrap();
        let (frames, _) = run(&mut anim, 2000);
        assert_eq!(frames, 220);
        assert!(
            anim.sprites.is_empty(),
            "every note must have flown off screen"
        );
    }

    /// M572 / AnimTask_EruptionLaunchRocks (src/battle_anim_fire.c:754-875):
    /// The first lab batch owns the visual gate on frames 19..99. Its
    /// last rock disappears at 100, and the script resumes at 101.
    #[test]
    fn eruption_launch_rocks_releases_seven_rocks() {
        let text = r#"{"moves":{"TEST":{"id":1,"entry":"E"}},"labels":{"E":[["createvisualtask","AnimTask_EruptionLaunchRocks",2],["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}"#;
        let d: MoveAnimsDb = serde_json::from_str(text).expect("test db");
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.species = ["CHARMANDER".into(), "SQUIRTLE".into()];
        let mut most = 0;
        while !a.is_done() && a.frame < 400 {
            a.tick();
            most = most.max(
                a.sprites
                    .iter()
                    .filter(|s| s.template == "gEruptionLaunchRockSpriteTemplate")
                    .count(),
            );
        }
        assert_eq!(most, 7, "one rock per sEruptionLaunchRockSpeeds entry");
        assert_eq!(a.frame, 83, "82 frames from the creation command to the next script command");
        assert!(a.sprites.is_empty(), "and every rock is gone");
    }
    /// M572 bolt framework: AnimTask_VoltTackleBolt (battle_anim_electric.c:
    /// 985-1076) fires a pair of bolts a frame, the head advancing 16px a
    /// call, until it crosses the target — 72 → 248 is eleven calls, six
    /// frames — and the task then holds until the last of the eleven bolts
    /// has lived its thirteen callbacks.
    #[test]
    fn volt_tackle_bolt_pairs_fly_until_the_last_one_dies() {
        let text = r#"{"moves":{"TEST":{"id":1,"entry":"E"}},"labels":{"E":[["createvisualtask","AnimTask_VoltTackleBolt",5,0],["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}"#;
        let d: MoveAnimsDb = serde_json::from_str(text).expect("test db");
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut most = 0;
        while !a.is_done() && a.frame < 400 {
            a.tick();
            most = most.max(
                a.sprites
                    .iter()
                    .filter(|s| s.template == "gVoltTackleBoltSpriteTemplate")
                    .count(),
            );
        }
        assert_eq!(most, 11, "eleven 16px steps from 72 to 248");
        assert_eq!(a.frame, 20, "five remaining frames of pairs + thirteen bolt frames, + the poll frame");
        assert!(a.sprites.is_empty(), "every bolt is gone");
    }

    /// The default branch of the head's start/end pair: args[0] = 1 starts at
    /// x = 256 and runs to -16 (seventeen calls), so the pairs fly for nine
    /// frames and the last of the seventeen bolts outlives them.
    #[test]
    fn volt_tackle_bolt_off_screen_variant() {
        let frames = spawn_end_frame(r#"["createvisualtask","AnimTask_VoltTackleBolt",5,1]"#);
        assert_eq!(frames, 23, "seventeen calls starting in CB1 = eight more frames, + thirteen, + the poll frame");
    }
    /// M572 unlocked a batch of sprite callbacks the anchor model made
    /// readable: each row spawns the template alone and waits it out, so the
    /// number is the ported lifetime plus the spawn frame — and, since M1035,
    /// plus the `waitforvisualfinish` poll frame that reads the count the
    /// frame before it ran.
    #[test]
    fn m572_unlocked_sprite_templates_hold_their_tables() {
        for (spawn, frames) in [
            // sAnim_SpinningSparkle: 5 x 3 frames + the end-observing step.
            (r#"["createsprite","gSpinningSparkleSpriteTemplate",1,2,0,0]"#, 18),
            // AnimWallSparkle begins the first cell in the creation frame.
            (r#"["createsprite","gSpecialScreenSparkleSpriteTemplate",1,2,0,0,0,0]"#, 22),
            (r#"["createsprite","gReflectSparkleSpriteTemplate",0,2,30,0,0,1]"#, 17),
            (r#"["createsprite","gEclipsingOrbSpriteTemplate",0,2,0,6,0,1]"#, 44),
            (r#"["createsprite","gSuperFangSpriteTemplate",1,2]"#, 11),
            // AnimMagentaHeart has already made two calls on the creation frame.
            (r#"["createsprite","gMagentaHeartSpriteTemplate",1,2,0,0]"#, 60),
            // The first Needle Arm translation runs on the spawn frame.
            (r#"["createsprite","gNeedleArmSpikeSpriteTemplate",1,2,0,0,0,0,10]"#, 12),
            (r#"["createsprite","gNeedleArmSpikeSpriteTemplate",1,2,0,0,0,0,30]"#, 32),
            // AnimSmallBubblePair_Step takes the first sample on creation.
            (r#"["createsprite","gSmallBubblePairSpriteTemplate",1,2,0,0,10,0]"#, 12),
            // AnimSparklingStars: data[0] = args[5] drives the translation.
            (r#"["createsprite","gSparklingStarsSpriteTemplate",1,2,0,0,0,0,0,10,0,0]"#, 13),
            // AnimBreathPuff: data[0] = 52.
            (r#"["createsprite","gBreathPuffSpriteTemplate",1,2,0,0,0]"#, 55),
        ] {
            let got = spawn_end_frame(spawn);
            assert_eq!(got, frames, "{spawn}");
        }
    }
    /// M582 hardware fade: BeginHardwarePaletteFade's y walks one unit every
    /// delay+1 frames (the first unit immediately), the frame that overshoots
    /// the target arms the finish and the *next* frame's blend-register pass
    /// clears `active` (palette.c:684-760).
    #[test]
    fn hardware_fade_steps_one_unit_every_delay_plus_one_frames() {
        let mut up = HwFade::begin(3, 0, 10);
        assert_eq!(up.run_out(), 42, "11 steps of 4 frames, the first immediate");
        let mut down = HwFade::begin(3, 10, 0);
        assert_eq!(down.run_out(), 42, "the down ramp is symmetric");
        let mut fast = HwFade::begin(0, 0, 16);
        assert_eq!(fast.run_out(), 18, "delay 0 walks a unit a frame");
        assert!(!fast.active, "and the fade ends inactive");
    }

    /// The task that arms the singleton destroys itself on the first step
    /// that finds it idle, so it outlives the fade by a frame.
    #[test]
    fn hardware_fade_task_holds_until_the_fade_ends() {
        for (operands, frames) in [("248,3,0,10,0", 44), ("248,3,10,0,1", 44), ("248,0,0,16,0", 20)]
        {
            let got = spawn_end_frame(&format!(
                r#"["createvisualtask","AnimTask_HardwarePaletteFade",2,{operands}]"#
            ));
            assert_eq!(got, frames, "{operands}");
        }
    }

    /// M582 / AnimFlyingSandCrescent (battle_anim_rock.c:484-523): the
    /// crescent starts at x = -64 and crosses at args[1]/256 px a frame,
    /// dying once x + x2 passes 272 — the near edge is never tested.
    #[test]
    fn flying_sand_crescent_crosses_the_screen() {
        // 2304/256 = 9px a frame: (272 + 64) / 9 = 38 frames.
        let nine = spawn_end_frame(
            r#"["createsprite","gFlyingSandCrescentSpriteTemplate",0,40,10,2304,96,1]"#,
        );
        assert_eq!(nine, 40);
        // 2816/256 = 11px a frame: 31 frames.
        let eleven = spawn_end_frame(
            r#"["createsprite","gFlyingSandCrescentSpriteTemplate",0,40,0,2816,96,0]"#,
        );
        assert_eq!(eleven, 33);
    }
    /// M582's batch: the residual head of the M572 ranking.  Each row spawns
    /// the template/task alone and waits it out, so the number is the ported
    /// lifetime plus the spawn frame.
    #[test]
    fn m582_batch_holds_its_ported_lifetimes() {
        for (spawn, frames) in [
            // AnimTranslateWebThread: |dx| << 8 / args[2] = 42 frames for the
            // 104px gap and args[2] = 512 — the ROM's own `d0` walks 41 → 0
            // over the 42 frames its creation frame already counted (M1036's
            // dump of STRING_SHOT's `gSprites`).
            (r#"["createsprite","gWebThreadSpriteTemplate",1,2,20,0,512,20,1]"#, 44),
            // AnimEyeSparkle_Step: the 20-frame table + the end step.
            (r#"["createsprite","gEyeSparkleSpriteTemplate",1,2,0,0]"#, 22),
            // AnimBubbleEffect_Step: sAffineAnim_Bubble's 0 + 20 frames.
            (r#"["createsprite","gWaterBubbleSpriteTemplate",1,2,0,0,0]"#, 23),
            // AnimRockFragment: data[0] = args[4] then the linear countdown.
            (r#"["createsprite","gRockFragmentSpriteTemplate",1,2,0,0,0,0,12,0]"#, 15),
            // AnimLargeFlame_Step: destroyed on the args[2]th call.
            (r#"["createsprite","gLargeFlameScatterSpriteTemplate",1,2,0,0,20,0,0,0]"#, 21),
            // AnimHornHit_Step: data[1] counts args[2] down (first step folded in creation CB2).
            (r#"["createsprite","gHornHitSpriteTemplate",1,2,0,0,10]"#, 11),
            // sStretchAttackerAffineAnimCmds: 8 frames + the end step.
            (r#"["createvisualtask","AnimTask_AttackerStretchAndDisappear",2]"#, 10),
            // Three passes over two eight-frame deltas and one LOOP, then END.
            (r#"["createvisualtask","AnimTask_DefenseCurlDeformMon",5]"#, 53),
            // sSlackOffSquishAffineAnimCmds: 56 frames + the end step.
            (r#"["createvisualtask","AnimTask_SlackOffSquish",2,0]"#, 58),
            // The initializer and RunTasks both step on the spawn frame.
            (r#"["createvisualtask","AnimTask_ShakeAndSinkMon",5,0,2,0,96,30]"#, 30),
            // RunTasks takes the first of 16 * (delay + 1) steps on the
            // creation frame. Camouflage releases the task on 140, having
            // created it on 109. The script observes its death next frame.
            (r#"["createvisualtask","AnimTask_AttackerFadeFromInvisible",5,1]"#, 33),
            (r#"["createvisualtask","AnimTask_AttackerFadeFromInvisible",5,3]"#, 65),
        ] {
            let got = spawn_end_frame(spawn);
            assert_eq!(got, frames, "{spawn}");
        }
    }

    /// M894 / AnimGrantingStars (battle_anim_effects_1.c:4159-4171): Cosmic
    /// Power's and Wish's star moves to the *attacker's* anchor (args[2] = 0),
    /// takes args[0] through `SetAnimSpriteInitialXOffset` — -15 here, so 57 in
    /// render coordinates — and then walks `TranslateSpriteLinearFixedPoint`:
    /// args[3]/args[4] = 0/32 a call, 1px every eight calls, for args[5] calls.
    #[test]
    fn granting_stars_drift_up_and_expire() {
        let s = r#"["createsprite","gGrantingStarsSpriteTemplate",0,2,-15,0,0,0,32,60]"#;
        let d = db(&format!(
            r#"{{"E":[{s},["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}"#
        ));
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut path = Vec::new();
        let mut anchor = None;
        for _ in 0..64 {
            a.tick();
            path.push(a.sprites().first().map(|sp| (sp.x, MoveAnim::offset(sp))));
            if anchor.is_none() {
                anchor = a.sprites().first().map(|sp| sp.anchor_override);
            }
        }
        assert!(!a.spawn_log[0].default_lifetime, "not a fallback any more");
        assert_eq!(path[0].unwrap(), (-15, (0, 0)), "on the attacker, mid-frame");
        // args[2] = 0 hands the placement to the attacker's own anchor, which
        // is also where the renderer hangs it (`anchor_override`).
        assert_eq!(anchor, Some(Some(ANIM_ATTACKER)));
        assert_eq!(path[6].unwrap().1, (0, 0), "still under a pixel");
        assert_eq!(path[7].unwrap().1, (0, 1), "1px up every eight calls");
        assert_eq!(path[59].unwrap().1, (0, 7), "seven pixels by the sixtieth");
        // data[0] counted 60 calls: the call that finds it empty only installs
        // the stored destroy, so the sixty-second still draws the star and the
        // one after it does not.
        assert!(path[60].is_some(), "up on its sixty-first call");
        assert!(path[61].is_none(), "the stored DestroyAnimSprite lands next");
        assert_eq!(spawn_end_frame(s), 63);
        // The same-args copy of a foe attacker walks the initial offset the
        // other way — the sign is `SetAnimSpriteInitialXOffset`'s, not the
        // argv's — while the sprite itself stays on the attacker's anchor.
        let mut b = MoveAnim::new(&d, "TEST", false, true, 0).unwrap();
        b.tick();
        assert_eq!(b.sprites()[0].x, 15, "`SetAnimSpriteInitialXOffset` mirrors it");
        assert_eq!(b.sprites()[0].side, ANIM_ATTACKER);
    }

    /// M894 / AnimSludgeProjectile (battle_anim_poison.c:187-205): Sludge's
    /// blob leaves the *attacker* — `InitSpritePosToAnimAttacker(sprite, 1)`
    /// with args[0]/args[1], whatever side the createsprite named — for the
    /// target's centre, at args[2] = 40 frames a flight and arcing by -30
    /// (upward), `InitAnimArcTranslation` + `TranslateAnimHorizontalArc`.
    #[test]
    fn sludge_projectile_arcs_from_the_attacker() {
        let s = r#"["createsprite","gSludgeProjectileSpriteTemplate",1,2,20,0,40,0]"#;
        let d = db(&format!(
            r#"{{"E":[{s},["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}"#
        ));
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.species[0] = "CHARMANDER".into(); a.species[1] = "SQUIRTLE".into();
        let mut path = Vec::new();
        let mut up = None;
        for _ in 0..44 {
            a.tick();
            path.push(a.sprites().first().map(|sp| MoveAnim::offset(sp)));
            if up.is_none() {
                up = a.sprites().first().map(|sp| (sp.x, sp.y, sp.anchor_override));
            }
        }
        assert!(!a.spawn_log[0].default_lifetime, "not a fallback");
        // The sprite is anchored on the attacker although the script named the
        // target (the subpriority operand), and args[0] reaches it first.
        assert_eq!(up, Some((20, 0, Some(ANIM_ATTACKER))));
        // `TranslateAnimHorizontalArc` overwrites y2 from the linear half and
        // *then* adds this call's sine, so the first call already carries 2px
        // of the -30 amplitude (data[7] = 0x8000 / 40 = 819, the table's
        // index 3) on top of its 1px of rise.
        assert_eq!(path[0].unwrap(), (2, -4));
        // The sine's quarter turn lands on the twentieth call: the amplitude
        // itself plus the linear half's own -23 (4px of climb in 20 calls).
        assert_eq!(path[19].unwrap().1, -30 + -23);
        // The x half walks the 84px gap at 537/256 a call, and the ROM's own
        // truncation leaves the last of them off (536 * 40 >> 8 = 83).
        assert_eq!(path[39].unwrap().0, 83);
        assert!(path[39].is_some(), "still up on its fortieth call");
        assert!(path[40].is_none(), "the call that finds data[0] empty destroys");
        assert_eq!(spawn_end_frame(s), 42);
    }

    /// M894 / AnimVoltTackleOrbSlide (battle_anim_electric.c:900-926): the orb
    /// grows on the attacker for 41 calls and then slides 16px a call — the
    /// attacker's *own* mon sprite with it — dying once `(u16)(x + 80) > 400`.
    #[test]
    fn volt_tackle_orb_grows_then_slides_off() {
        let d = db(r#"{"E":[["createsprite","gVoltTackleOrbSlideSpriteTemplate",0,1],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut drift = Vec::new();
        let mut mon = Vec::new();
        for _ in 0..60 {
            a.tick();
            drift.push(a.sprites().first().map(|sp| MoveAnim::offset(sp).0));
            // The attacker is the player here: `mon_sprite_offsets` is
            // (enemy, player).
            mon.push(a.mon_sprite_offsets().2);
        }
        assert!(!a.spawn_log[0].default_lifetime, "not a fallback");
        assert_eq!(drift[0], Some(0), "the orb only grows at first");
        assert_eq!(drift[40], Some(0), "41 calls of growth");
        assert_eq!(drift[41], Some(16), "then 16px a call");
        assert_eq!(mon[41], 16, "the attacker's own sprite slides with it");
        // (u16)(72 + 16m + 80) > 400 on the sixteenth slide, i.e. call 57.
        assert!(drift[55].is_some(), "up on its 56th call");
        assert!(drift[56].is_none(), "destroyed on the 57th");
        assert_eq!(spawn_end_frame(r#"["createsprite","gVoltTackleOrbSlideSpriteTemplate",0,1]"#), 58);
        // A foe's orb slides the other way and dies off the *left* edge: its
        // x wraps the u16 on the seventeenth slide (176 - 272 = -96).
        let mut b = MoveAnim::new(&d, "TEST", false, true, 0).unwrap();
        let mut off = Vec::new();
        for _ in 0..60 {
            b.tick();
            off.push(b.sprites().first().map(|sp| MoveAnim::offset(sp).0));
        }
        assert!(off[56].is_some(), "up on its 57th call");
        assert!(off[57].is_none(), "gone on the 58th");
    }

    /// M894 / AnimSleepLetterZ (battle_anim_effects_1.c:4242-4273): REST's Z
    /// sits on the attacker (args[0] = 4 toward the *player's* side, args[1] =
    /// -10 up), rises by `-(data[0] / 40)` with data[0] taking the call numbers
    /// as its run-sum, leans by `data[4] / 10`, and dies on its 61st call.
    #[test]
    fn rest_letter_z_drifts_and_expires() {
        let s = r#"["createsprite","gSleepLetterZSpriteTemplate",0,2,4,-10,16,0,0]"#;
        let d = db(&format!(
            r#"{{"E":[{s},["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}"#
        ));
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut seen = Vec::new();
        for _ in 0..64 {
            a.tick();
            seen.push(a.sprites().first().map(|sp| (sp.x, sp.y, MoveAnim::offset(sp))));
        }
        assert!(!a.spawn_log[0].default_lifetime, "not a fallback");
        assert_eq!(seen[0].unwrap().0, 4, "args[0] to the right of the anchor");
        assert_eq!(seen[0].unwrap().1, -10, "args[1] up");
        // `data[0]` takes the call numbers as a run-sum — `data[0] += data[1]`
        // with data[1] still 0 on the first call — so it reads 0, 0, 1, 3, 6,
        // 10, 15, 21 … and `-(data[0] / 40)` first goes nonzero (its 45) on the
        // eleventh call.
        let ys: Vec<i32> = seen.iter().take(11).map(|s| s.unwrap().2 .1).collect();
        assert_eq!(ys, [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, -1]);
        // The drift takes `data[3] * 2` a call into `data[4] / 10`, so the
        // offsets step 0, 1, 2 … as the accumulator passes 10, 20 … — 1 on the
        // sixth call, 2 on the eleventh (C division truncates toward zero).
        let xs: Vec<i32> = seen.iter().take(12).map(|s| s.unwrap().2 .0).collect();
        assert_eq!(&xs[..6], &[0, 0, 0, 0, 0, 1]);
        assert_eq!(&xs[9..], &[1, 2, 2]);
        assert!(seen[59].is_some(), "up on its sixtieth call");
        assert!(seen[60].is_none(), "the 61st destroys it");
        assert_eq!(spawn_end_frame(s), 62);
    }

    /// M894 / AnimYawnCloud (battle_anim_effects_3.c:3459-3486): the cloud
    /// starts on the *attacker* and walks to the *target* — where
    /// `Cmd_createsprite` planted it — over 64 calls, waving eight pixels with
    /// a 32-call period, then flashes four times and dies on its 66th call.
    #[test]
    fn yawn_cloud_walks_to_the_target_and_flashes_out() {
        let s = r#"["createsprite","gYawnCloudSpriteTemplate",1,5,2]"#;
        let d = db(&format!(
            r#"{{"E":[{s},["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}"#
        ));
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.species[0] = "CHARMANDER".into(); a.species[1] = "SQUIRTLE".into();
        let target = (
            a.anchor(ANIM_TARGET).coord_x(),
            a.pic_offset_y_side(ANIM_TARGET),
        );
        let mut seen = Vec::new();
        for _ in 0..70 {
            a.tick();
            seen.push(
                a.sprites()
                    .first()
                    .map(|sp| (MoveAnim::offset(sp), MoveAnim::sprite_hidden(sp))),
            );
        }
        assert!(!a.spawn_log[0].default_lifetime, "not a fallback");
        let (offset, hidden) = seen[0].expect("up at once");
        // The first step's walk is folded in: one 64th of the way there.
        // `InitYawnCloudPosition`'s own step is (176 - 72) << 4 / 64 = 26
        // sixteenths of a pixel a call, so the first call moves it one pixel of
        // the 104 it has to walk.
        assert_eq!(offset.0, 1, "one pixel of the 104 to go");
        assert!(!hidden, "not flashing yet");
        // The walk lands on the target: 64 calls of a 1/16px accumulator.
        let (at_target, _) = seen[63].expect("still up");
        assert_eq!(at_target.0, target.0 - 72, "there on the 64th call — and past it");
        assert_eq!(seen[64].unwrap().0 .0, target.0 - 72 + 1, "the accumulator keeps walking");
        // The wave is `Sin((age * 8) & 0xFF, 8)` on top of the walk: the
        // eighth call's angle (64) is its crest, so the -6 the walk has made by
        // then shows as +2, and the sixteenth call's zero crossing (angle 128)
        // leaves the walk's own -12.
        assert_eq!(seen[7].unwrap(), ((13, 2), false));
        assert_eq!(seen[15].unwrap().0 .1, -11);
        // Past the 59th call it flashes every second call: invisible on the
        // 60th, 62th … and destroyed by the fourth count on the 66th.
        assert!(!seen[58].unwrap().1, "still solid on its 59th call");
        assert!(seen[59].unwrap().1, "flashing on its 60th");
        assert!(seen[60].unwrap().1, "and still on the 61st (the gate skips one)");
        assert!(!seen[61].unwrap().1, "solid again on the 62nd");
        assert!(seen[64].unwrap().1, "the third count leaves it invisible");
        assert!(seen[64].is_some(), "up on its 65th call");
        assert!(seen[65].is_none(), "destroyed on the 66th");
        assert_eq!(spawn_end_frame(s), 67);
    }

    /// M894 / AnimWishStar (battle_anim_effects_3.c:2077-2113): the star enters
    /// at the edge opposite the attacker (the player's at `DISPLAY_WIDTH + 16`)
    /// and flies across, dropping a mini twinkling star every third call, until
    /// `x + x2 + 32` leaves the u32 screen test — for the player's star that is
    /// the call its x2 walks past the left edge and the sum goes negative.
    #[test]
    fn wish_star_crosses_the_screen_and_sheds_starlets() {
        let s = r#"["createsprite","gWishStarSpriteTemplate",0,40]"#;
        let d = db(&format!(
            r#"{{"E":[{s},["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}"#
        ));
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut seen = Vec::new();
        let mut starlets = Vec::new();
        for _ in 0..70 {
            a.tick();
            seen.push(
                a.sprites()
                    .iter()
                    .filter(|sp| sp.template == "gWishStarSpriteTemplate")
                    .map(|sp| (sp.x, MoveAnim::offset(sp)))
                    .next(),
            );
            if starlets.len() < 12 {
                starlets.push(
                    a.sprites()
                        .iter()
                        .filter(|sp| sp.template == "gMiniTwinklingStarSpriteTemplate")
                        .count(),
                );
            }
        }
        assert!(!a.spawn_log[0].default_lifetime, "not a fallback");
        let (x0, offset) = seen[0].expect("up at once");
        // The absolute edge minus the anchor the sprite renders from (72).
        assert_eq!(x0, DISPLAY_WIDTH as i16 + 16 - 72);
        assert_eq!(offset, (-4, 0), "the first 72 sixteenths are already in");
        // 72 a call into x2 (1px every 16/72 ≈ 0.22 calls), 16 a call into y2.
        assert_eq!(seen[9].unwrap().1 .0, -45, "72 * 10 >> 4");
        // data[1] grows 16 a call and y2 takes its `>> 8`: nothing lands until
        // the sixteenth call, whose own 1px is the first.
        assert_eq!(seen[9].unwrap().1 .1, 0);
        assert_eq!(seen[15].unwrap().1, (-72, 1));
        // A mini star every third call: the starlet is in the list from its
        // creation frame on, so ticks 1-2 carry the star alone and every third
        // tick one more appears.
        assert_eq!(starlets, [0, 0, 1, 1, 1, 2, 2, 2, 3, 3, 3, 4]);
        assert!(seen[63].is_some(), "up on its 64th call");
        assert!(seen[64].is_none(), "destroyed on the 65th");
        assert_eq!(spawn_end_frame(s), 66);
        // A foe attacker's star enters from the left edge and crosses the
        // *right* one: `16 + x2` passes 304 on the same sixty-fifth call the
        // player's own sum wraps on.
        let mut b = MoveAnim::new(&d, "TEST", false, true, 0).unwrap();
        let mut foe = Vec::new();
        for _ in 0..70 {
            b.tick();
            foe.push(b.sprites().iter().find(|sp| {
                sp.template == "gWishStarSpriteTemplate"
            }).map(|sp| MoveAnim::offset(sp)));
        }
        assert_eq!(foe[0].unwrap().0, 4, "in from the left, moving right");
        assert!(foe[63].is_some(), "up on its 64th call");
        assert!(foe[64].is_none(), "gone on the 65th — the same call");
    }

    /// M894 / AnimMiniTwinklingStar (battle_anim_effects_3.c:2115-2160): the
    /// starlets the wish star sheds blink through their first 30 calls, blink
    /// the other way through 60, and `DestroySprite` ends them on the 61st —
    /// without touching `gAnimVisualTaskCount` (`CreateSpriteAndAnimate` never
    /// counted them, so no `waitforvisualfinish` can see them).
    #[test]
    fn wish_stars_starlets_blink_and_fade_uncounted() {
        let d = db(r#"{"E":[["createsprite","gWishStarSpriteTemplate",0,40],
                              ["waitforvisualfinish"],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        // The starlet the third call sheds — always the *oldest* one on screen,
        // so one entry per age of its own 61-call life.
        let mut by_age: std::collections::BTreeMap<u32, bool> = Default::default();
        for _ in 0..64 {
            a.tick();
            let oldest = a
                .sprites()
                .iter()
                .filter(|sp| sp.template == "gMiniTwinklingStarSpriteTemplate")
                .max_by_key(|sp| sp.age);
            if let Some(sp) = oldest {
                by_age.insert(sp.age, MoveAnim::sprite_hidden(sp));
            }
        }
        assert_eq!(by_age.len(), 60, "the starlet survives the first 60 callbacks");
        assert_eq!(*by_age.keys().next().unwrap(), 1, "the first blink tick runs on creation");
        assert_eq!(*by_age.keys().last().unwrap(), 60, "gone on the 61st call");
        // `data[1]` hits 2 on every second call, so the blink is on/off …
        let phase: Vec<bool> = (1..=6).map(|age| by_age[&age]).collect();
        assert_eq!(phase, [false, true, true, false, false, true]);
        // … until it turns solid again and then winks out for good.
        assert_eq!(by_age[&59], false);
        assert_eq!(by_age[&60], true);
    }

    /// M1031 / SlideMonToOffset (battle_anim_mon_movement.c:500-527):
    /// LOW_KICK's attacker leg — `[0, 20, 0, 0, 4]`, i.e. the mon is walked
    /// from its own `x` to `x + 20` over four calls at `(20 << 8) / 4 = 1280`
    /// a call, and the offset is *kept* (the stored callback is a plain
    /// `DestroyAnimSprite`).  The first write is the creation frame's own
    /// call: the ROM's dump has the mon at `x2 = 5` on frame 7, the frame its
    /// `createsprite` runs on.
    #[test]
    fn slide_mon_to_offset_walks_the_mon_in_four_calls() {
        let d = db(r#"{"E":[["createsprite","gSlideMonToOffsetSpriteTemplate",0,2,0,20,0,0,4],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut xs = Vec::new();
        for _ in 0..8 {
            a.tick();
            // mon_sprite_offsets is (enemy, player); the attacker is the
            // player here, so the third field is the mon that slides.
            xs.push(a.mon_sprite_offsets().2);
        }
        assert_eq!(xs, [5, 10, 15, 20, 20, 20, 20, 20]);
        // The two tail calls: `TranslateSpriteLinearByIdFixedPoint` finding
        // `data[0]` empty only installs the stored callback, and the destroy
        // runs on the call after it — the mon keeps the 20 px in between.
        assert_eq!(spawn_end_frame(
            r#"["createsprite","gSlideMonToOffsetSpriteTemplate",0,2,0,20,0,0,4]"#), 7);
        assert!(!a.spawn_log[0].default_lifetime, "a ported callback");
    }

    /// The same template against the *foe*'s battler — DOUBLE_EDGE's second
    /// leg, `[1, -32, 0, 0, 3]`: `SlideMonToOffset` negates `args[1]` for a
    /// battler on the other side of the field, so the foe's sprite walks
    /// +32 px's worth of sub-pixels over three calls — which is 2730 a call,
    /// and `>> 8` lands the last one on 31, not 32 (the ROM's own dump reads
    /// 10, 21, 31 on frames 70-72).
    #[test]
    fn slide_mon_to_offset_mirrors_a_foe_battler() {
        // DOUBLE_EDGE's own second leg — `createsprite …, ANIM_ATTACKER, 2, 1,
        // -32, 0, 0, 3` — where the player names the *foe* as the battler.
        let d = db(r#"{"E":[["createsprite","gSlideMonToOffsetSpriteTemplate",0,2,1,-32,0,0,3],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        // A foe *attacker* with the same +20 leg: the mirror flips its sign.
        let d2 = db(r#"{"E":[["createsprite","gSlideMonToOffsetSpriteTemplate",0,2,0,20,0,0,4],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut ys = Vec::new();
        for _ in 0..4 {
            a.tick();
            ys.push(a.mon_sprite_offsets().0);
        }
        assert_eq!(ys, [10, 21, 31, 31], "the foe's own sprite");
        let mut b = MoveAnim::new(&d2, "TEST", false, true, 0).unwrap();
        let mut xs = Vec::new();
        for _ in 0..4 {
            b.tick();
            xs.push(b.mon_sprite_offsets().0);
        }
        assert_eq!(xs, [-5, -10, -15, -20], "mirrored for a foe battler");
    }

    /// M1031 / SlideMonToOriginalPos (battle_anim_mon_movement.c:443-490):
    /// DOUBLE_EDGE's five-call tail, `[0, 0, 5]` from the 20 px/12 px the
    /// slide and the tilt left the mon carrying.  `data[5]`/`data[6]` are that
    /// starting sub-pixel, so each call writes `(acc >> 8) + x2` — the ROM's
    /// own dump reads `x2 = 16 12 8 4 0` and `y2 = 9 7 4 2 0` on frames
    /// 127-131, the second of them only because `>> 8` *floors* a negative
    /// accumulator ((-12 << 8) / 5 = -614, whose halves run -3, -5, -8, -10,
    /// -12).
    #[test]
    fn slide_mon_to_original_pos_lerps_the_offset_away() {
        let d = db(r#"{"E":[["createsprite","gSlideMonToOriginalPosSpriteTemplate",0,2,0,0,5],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.battlers[0].x2 = 20;
        a.battlers[0].y2 = 12;
        let mut xs = Vec::new();
        let mut ys = Vec::new();
        for _ in 0..6 {
            a.tick();
            let (ex, ey, px, py) = a.mon_sprite_offsets();
            assert_eq!((ex, ey), (0, 0), "the foe's sprite is not touched");
            xs.push(px);
            ys.push(py);
        }
        assert_eq!(xs, [16, 12, 8, 4, 0, 0]);
        assert_eq!(ys, [9, 7, 4, 2, 0, 0]);
        // The last call is `_Step`'s own `data[0] == 0` half: it clears the two
        // axes and destroys the sprite, so the animation is one call shorter
        // than `...ToOffset`'s stored-callback tail.
        assert_eq!(spawn_end_frame(
            r#"["createsprite","gSlideMonToOriginalPosSpriteTemplate",0,2,0,0,5]"#), 7);
        // LOW_KICK's `[0, 1, 4]` names the x axis alone: the y half keeps a
        // zero step (and so rides `data[6]`), and the end call leaves it —
        // only x2 is cleared.
        let d = db(r#"{"E":[["createsprite","gSlideMonToOriginalPosSpriteTemplate",0,2,0,1,4],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut b = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        b.battlers[0].x2 = 20;
        b.battlers[0].y2 = 12;
        let mut xs = Vec::new();
        let mut ys = Vec::new();
        for _ in 0..5 {
            b.tick();
            let (_, _, px, py) = b.mon_sprite_offsets();
            xs.push(px);
            ys.push(py);
        }
        assert_eq!(xs, [15, 10, 5, 0, 0]);
        assert_eq!(ys, [12, 12, 12, 12, 12], "x only: the y offset stays put");
    }

    /// M1072: the port's path to a **general table** animation — the
    /// `B_ANIM_FUTURE_SIGHT_HIT` label the delayed landing's `playanimation`
    /// names (`data/battle_scripts_1.s:3472` → `General_FutureSightHit`,
    /// `data/battle_anim_scripts.s:10804-10822`), which no `moves` entry
    /// reaches (`MoveAnimsDb::script_for` walks the move table only).
    ///
    /// The script's opening `createvisualtask AnimTask_SetAnimTargetToBattlerTarget`
    /// is a one-line redirect that destroys itself in its own callback
    /// (`battle_anim_utility_funcs.c:935-939`): it must leave **no task**
    /// behind.  Before this the name fell into the declared 25-frame default,
    /// so `spawn_log` carried a `default_lifetime` record; the cast here is
    /// the player and the target the foe, which is the redirect the port
    /// spells with the constructor argument.
    #[test]
    fn the_future_sight_hit_plays_from_its_label() {
        let db = MoveAnimsDb::shared();
        let mut a = MoveAnim::from_label(db, "General_FutureSightHit", true, false, 0)
            .expect("the general table carries the label");
        assert_eq!(a.script_label(), "General_FutureSightHit");
        let mut target_shakes = Vec::new();
        while !a.is_done() && a.frame < 2000 {
            a.tick();
            // `live_mon_shake` is (enemy, player); the target is the foe here
            // (`target_is_player == false`), so its own leg is the first pair.
            let (ex, ey, _, _) = a.live_mon_shake();
            if (ex, ey) != (0, 0) {
                target_shakes.push((ex, ey));
            }
        }
        assert!(a.is_done(), "the label's own script reaches its `end`");
        assert_eq!(a.frame, 158, "…in its own 158 frames");
        assert_eq!(target_shakes.len(), 36, "both ShakeMon legs move the target");
        assert!(
            target_shakes.iter().all(|&p| p == (4, 0)),
            "amp_x 4 on ANIM_TARGET: {target_shakes:?}"
        );
        assert_eq!(
            a.sfx_log.iter().map(|e| (e.frame, e.song, e.pan)).collect::<Vec<_>>(),
            vec![(1, 182, -64), (39, 177, 63), (48, 177, 63)],
            "SE_M_PSYBEAM then the two SE_M_SUPERSONIC cues"
        );
        assert!(
            a.spawn_log.iter().all(|s| !s.default_lifetime),
            "every spawn is a ported body — the opening redirect is not a task: {:?}",
            a.spawn_log.iter().map(|s| (&s.kind, &s.name)).collect::<Vec<_>>()
        );
        assert!(
            a.sprites.is_empty() && a.visual_tasks.is_empty(),
            "nothing left running on the last frame"
        );
        // The other orientation — the *foe's* shot at the player
        // (`BS_ATTACKER` = the foe, the redirect's `gBattlerTarget` = the
        // player).  The script is identical, so only the constructor's
        // `target_is_player` can steer the shake to the player's own leg.
        let mut b = MoveAnim::from_label(db, "General_FutureSightHit", false, true, 0)
            .expect("the general table carries the label");
        let mut player_shakes = 0;
        while !b.is_done() && b.frame < 2000 {
            b.tick();
            // `live_mon_shake` is (enemy, player): the target is the player.
            let (_, _, px, py) = b.live_mon_shake();
            if (px, py) != (0, 0) {
                player_shakes += 1;
            }
        }
        assert_eq!(b.frame, 158, "the same script runs the same length");
        assert_eq!(player_shakes, 36, "the mirrored cast shakes the player's mon");
    }

    /// The pair's other label — `B_ANIM_DOOM_DESIRE_HIT` →
    /// `General_DoomDesireHit` (`data/battle_anim_scripts.s:10824`) — opens
    /// with the same redirect, and it leaves no task there either: the
    /// `playanimation` pair both spell their target through the constructor.
    /// (The script's own `AnimTask_DoomDesireLightBeam` is still the declared
    /// default — that long tail is not this slice's, `docs/regression-m1048`
    /// §5.)
    #[test]
    fn the_target_redirect_leaves_no_task_in_the_doom_desire_label() {
        let db = MoveAnimsDb::shared();
        let mut a = MoveAnim::from_label(db, "General_DoomDesireHit", true, false, 0)
            .expect("the general table carries the label");
        let mut guard = 0;
        while !a.is_done() && guard < 2000 {
            a.tick();
            guard += 1;
        }
        assert!(a.is_done(), "the label's own script reaches its `end`");
        assert!(
            !a.spawn_log
                .iter()
                .any(|s| s.name == "AnimTask_SetAnimTargetToBattlerTarget"),
            "the redirect is not a task to wait on: {:?}",
            a.spawn_log.iter().map(|s| (&s.kind, &s.name, s.default_lifetime)).collect::<Vec<_>>()
        );
        // Its first spawn is the opening palette-blend sprite: before this the
        // redirect's 25-frame default took that slot.
        assert_eq!(a.spawn_log[0].kind, "sprite");
        assert_eq!(a.spawn_log[0].name, "gSimplePaletteBlendSpriteTemplate");
        assert!(!a.spawn_log[0].default_lifetime);
    }

    /// M1073: the pair's other landing label, `B_ANIM_DOOM_DESIRE_HIT` →
    /// `General_DoomDesireHit` (`data/battle_anim_scripts.s:10824-10853`,
    /// `data/battle_scripts_1.s:3474-3475`) — the same interpreter and the
    /// same opening redirect as its twin, with its own script: the white
    /// palette flash, the light-beam task, the three CONFUSE RAY cues, the
    /// in-place shake, the five explosion sprites and the closing flash.
    ///
    /// Two known ported-shape facts stay visible here: the opening
    /// `AnimTask_SetAnimTargetToBattlerTarget` leaves no task behind (it
    /// destroys itself in its own callback), and
    /// `AnimTask_DoomDesireLightBeam` is still one of the L4 audit's declared
    /// defaults (`docs/regression-m1048` §5) — every *other* body on this
    /// script is a ported one.
    #[test]
    fn the_doom_desire_hit_plays_from_its_label() {
        let db = MoveAnimsDb::shared();
        let mut a = MoveAnim::from_label(db, "General_DoomDesireHit", true, false, 0)
            .expect("the general table carries the label");
        assert_eq!(a.script_label(), "General_DoomDesireHit");
        let mut shakes = Vec::new();
        while !a.is_done() && a.frame < 2000 {
            a.tick();
            // `live_mon_shake` is (enemy, player); the target is the foe here.
            let (ex, ey, _, _) = a.live_mon_shake();
            if (ex, ey) != (0, 0) {
                shakes.push((ex, ey));
            }
        }
        assert!(a.is_done(), "the label's own script reaches its `end`");
        assert_eq!(a.frame, 224, "…in its own 224 frames");
        let mut uniq = shakes.clone();
        uniq.sort_unstable();
        uniq.dedup();
        assert_eq!(
            (shakes.len(), uniq),
            (37, vec![(-10, 0), (10, 0)]),
            "ShakeMonInPlace 10,0,20 rocks the target both ways: {shakes:?}"
        );
        assert_eq!(
            a.sfx_log.iter().map(|e| (e.frame, e.song, e.pan)).collect::<Vec<_>>(),
            vec![
                (74, 189, -64),
                (85, 189, 0),
                (96, 189, 63),
                (123, 170, 63),
                (131, 170, 63),
                (139, 170, 63),
                (147, 170, 63),
                (155, 170, 63),
            ],
            "three SE_M_CONFUSE_RAY cues (attacker / neutral / target) then five SE_M_SELF_DESTRUCT"
        );
        assert!(
            !a.spawn_log
                .iter()
                .any(|s| s.name == "AnimTask_SetAnimTargetToBattlerTarget"),
            "the redirect is not a task to wait on: {:?}",
            a.spawn_log.iter().map(|s| (&s.kind, &s.name, s.default_lifetime)).collect::<Vec<_>>()
        );
        assert_eq!(a.spawn_log[0].kind, "sprite", "its first body is the opener");
        assert_eq!(a.spawn_log[0].name, "gSimplePaletteBlendSpriteTemplate");
        assert!(!a.spawn_log[0].default_lifetime);
        let defaults: Vec<&str> = a
            .spawn_log
            .iter()
            .filter(|s| s.default_lifetime)
            .map(|s| s.name.as_str())
            .collect();
        assert_eq!(
            defaults,
            vec!["AnimTask_DoomDesireLightBeam"],
            "the beam task is the documented declared default, and nothing else is"
        );
        assert!(
            a.sprites.is_empty() && a.visual_tasks.is_empty(),
            "nothing left running on the last frame"
        );
        // The mirrored cast — the foe's shot at the player — runs the same
        // script for the same 224 frames; only the constructor's
        // `target_is_player` steers the shake, and the two side pans flip.
        let mut b = MoveAnim::from_label(db, "General_DoomDesireHit", false, true, 0)
            .expect("the general table carries the label");
        let mut player_shakes = 0;
        while !b.is_done() && b.frame < 2000 {
            b.tick();
            let (_, _, px, py) = b.live_mon_shake();
            if (px, py) != (0, 0) {
                player_shakes += 1;
            }
        }
        assert_eq!(b.frame, 224, "the same script runs the same length");
        assert_eq!(player_shakes, 37, "the mirrored cast shakes the player's mon");
        assert_eq!(
            b.sfx_log.iter().map(|e| (e.frame, e.song, e.pan)).collect::<Vec<_>>(),
            vec![
                (74, 189, 63),
                (85, 189, 0),
                (96, 189, -63),
                (123, 170, -63),
                (131, 170, -63),
                (139, 170, -63),
                (147, 170, -63),
                (155, 170, -63),
            ],
            "SOUND_PAN_ATTACKER / SOUND_PAN_TARGET resolve the other way round"
        );
    }

    #[test]
    fn opponent_and_double_four_slot_move_animations_complete_and_mirror_panning() {
        let db = MoveAnimsDb::shared();
        let representative = [
            "WHIRLWIND",
            "ROAR",
            "TELEPORT",
            "MIRROR_COAT",
            "VOLT_TACKLE",
            "SKILL_SWAP",
            "EXTRASENSORY",
            "ATTRACT",
            "REFRESH",
            "SLEEP_TALK",
        ];
        for mv in representative {
            let mut player_cast = MoveAnim::new(db, mv, true, false, 0)
                .unwrap_or_else(|| panic!("missing player script for {mv}"));
            player_cast.species = ["CHARMANDER".into(), "CHARMANDER".into()];
            let (p_frames, p_sfx) = run(&mut player_cast, 1200);
            assert!(player_cast.is_done(), "{mv} player cast did not finish");
            assert!(
                player_cast.sprites.is_empty() && player_cast.visual_tasks.is_empty(),
                "{mv} player cast leaked sprites or tasks"
            );

            let mut foe_cast = MoveAnim::new(db, mv, false, true, 0)
                .unwrap_or_else(|| panic!("missing foe script for {mv}"));
            foe_cast.species = ["CHARMANDER".into(), "CHARMANDER".into()];
            assert_eq!(foe_cast.initial_x_offset(24), -player_cast.initial_x_offset(24));
            let (f_frames, f_sfx) = run(&mut foe_cast, 1200);
            assert!(foe_cast.is_done(), "{mv} foe cast did not finish");
            // Move_ROAR branches on AnimTask_IsTargetPlayerSide (+4 frames on player target),
            // and VOLT_TACKLE / SLEEP_TALK run off-screen boundary flights (+2..3 frames).
            let side_branched = matches!(mv, "ROAR" | "VOLT_TACKLE" | "SLEEP_TALK");
            if !side_branched {
                assert_eq!(
                    p_frames, f_frames,
                    "{mv} frame count should match between player and opponent casts"
                );
            }
            assert_eq!(
                p_sfx.len(),
                f_sfx.len(),
                "{mv} sfx cue count should match between player and opponent casts"
            );
            for ((pf, ps, pp), (ff, fs, fp)) in p_sfx.iter().zip(f_sfx.iter()) {
                assert_eq!(ps, fs, "{mv} sfx song mismatch");
                if !side_branched {
                    assert_eq!(pf, ff, "{mv} sfx frame mismatch");
                }
                if *pp != 0 {
                    assert_eq!(
                        pp.signum(),
                        -fp.signum(),
                        "{mv} side panning should invert for opponent cast ({pp} vs {fp})"
                    );
                }
            }
            assert!(
                foe_cast.sprites.is_empty() && foe_cast.visual_tasks.is_empty(),
                "{mv} foe cast leaked sprites or tasks"
            );
        }

        let double_cases = [
            ("HELPING_HAND", 0usize, 2usize),
            ("HELPING_HAND", 2, 0),
            ("HELPING_HAND", 1, 3),
            ("HELPING_HAND", 3, 1),
            ("SURF", 0, 1),
            ("SURF", 3, 2),
            ("EARTHQUAKE", 2, 1),
            ("SKILL_SWAP", 0, 3),
            ("SKILL_SWAP", 1, 2),
            ("ATTRACT", 2, 3),
            ("EXTRASENSORY", 3, 0),
            ("WHIRLWIND", 1, 0),
            ("MIRROR_COAT", 2, 3),
        ];
        let species = [
            "CHARMANDER".to_string(),
            "NIDORAN_M".to_string(),
            "PIKACHU".to_string(),
            "NIDORAN_F".to_string(),
        ];
        let expected_coords = [(32, 80), (200, 40), (90, 88), (152, 32)];
        for (mv, attacker, target) in double_cases {
            let mut anim = MoveAnim::new(db, mv, attacker & 1 == 0, target & 1 == 0, 0)
                .unwrap_or_else(|| panic!("missing double script for {mv}"));
            anim.bind_double_participants(attacker, target, species.clone());
            assert_eq!(
                (
                    anim.anchor(ANIM_ATTACKER).coord_x(),
                    anim.anchor(ANIM_ATTACKER).coord_y()
                ),
                expected_coords[attacker],
                "{mv} double attacker anchor slot {attacker}"
            );
            assert_eq!(
                (
                    anim.anchor(ANIM_TARGET).coord_x(),
                    anim.anchor(ANIM_TARGET).coord_y()
                ),
                expected_coords[target],
                "{mv} double target anchor slot {target}"
            );
            let (frames, _) = run(&mut anim, 1200);
            assert!(frames > 0 && anim.is_done(), "{mv} {attacker}->{target} did not finish");
            assert!(
                anim.sprites.is_empty() && anim.visual_tasks.is_empty(),
                "{mv} {attacker}->{target} leaked sprites or tasks"
            );
        }
    }

    #[test]
    fn buffered_oam_and_breath_sparkle_splat_templates_mirror_across_opponent_and_double_slots() {
        let db = MoveAnimsDb::shared();
        let species = [
            "CHARMANDER".to_string(),
            "SQUIRTLE".to_string(),
            "PIKACHU".to_string(),
            "BULBASAUR".to_string(),
        ];

        // Opponent DETECT & SWAGGER mirror X offsets and breath puff anim variant.
        let mut detect_player = MoveAnim::new(db, "DETECT", true, false, 0).unwrap();
        let mut detect_foe = MoveAnim::new(db, "DETECT", false, true, 0).unwrap();
        let mut p_sparkle_x = None;
        let mut f_sparkle_x = None;
        for _ in 0..120 {
            if !detect_player.is_done() {
                detect_player.tick();
                if let Some(sp) = detect_player
                    .sprites
                    .iter()
                    .find(|s| s.template == "gSpinningSparkleSpriteTemplate")
                {
                    p_sparkle_x.get_or_insert(sp.x);
                }
            }
            if !detect_foe.is_done() {
                detect_foe.tick();
                if let Some(sp) = detect_foe
                    .sprites
                    .iter()
                    .find(|s| s.template == "gSpinningSparkleSpriteTemplate")
                {
                    f_sparkle_x.get_or_insert(sp.x);
                }
            }
        }
        assert_eq!(p_sparkle_x, Some(20));
        assert_eq!(f_sparkle_x, Some(-20));

        let mut swagger_player = MoveAnim::new(db, "SWAGGER", true, false, 0).unwrap();
        let mut swagger_foe = MoveAnim::new(db, "SWAGGER", false, true, 0).unwrap();
        let mut p_puff = None;
        let mut f_puff = None;
        for _ in 0..180 {
            if !swagger_player.is_done() {
                swagger_player.tick();
                if let Some(sp) = swagger_player
                    .sprites
                    .iter()
                    .find(|s| s.template == "gBreathPuffSpriteTemplate")
                {
                    p_puff.get_or_insert((sp.x, sp.variant));
                }
            }
            if !swagger_foe.is_done() {
                swagger_foe.tick();
                if let Some(sp) = swagger_foe
                    .sprites
                    .iter()
                    .find(|s| s.template == "gBreathPuffSpriteTemplate")
                {
                    f_puff.get_or_insert((sp.x, sp.variant));
                }
            }
        }
        assert_eq!(p_puff, Some((32, 0)));
        assert_eq!(f_puff, Some((-32, 1)));

        // Four-slot double-battle coverage on newly buffered templates + child splat.
        for (mv, attacker, target) in [
            ("DETECT", 2usize, 2usize),
            ("DETECT", 3, 3),
            ("SWAGGER", 0, 3),
            ("SWAGGER", 1, 2),
            ("PECK", 2, 1),
            ("PECK", 3, 0),
            ("LOW_KICK", 0, 1),
            ("LOW_KICK", 1, 2),
            ("DOUBLE_KICK", 2, 3),
            ("TWINEEDLE", 3, 2),
        ] {
            let mut anim = MoveAnim::new(db, mv, attacker & 1 == 0, target & 1 == 0, 0).unwrap();
            anim.bind_double_participants(attacker, target, species.clone());
            let mut saw_double_kick_splat = false;
            for _ in 0..300 {
                if !anim.tick() {
                    break;
                }
                if mv == "DOUBLE_KICK"
                    && anim
                        .sprites
                        .iter()
                        .any(|s| s.template == "gBasicHitSplatSpriteTemplate" && !s.counted)
                {
                    saw_double_kick_splat = true;
                }
            }
            if mv == "DOUBLE_KICK" {
                assert!(saw_double_kick_splat, "DOUBLE_KICK must spawn uncounted child hit splat");
            }
            assert!(anim.is_done(), "{mv} {attacker}->{target} did not finish");
            assert!(
                anim.sprites.is_empty() && anim.visual_tasks.is_empty(),
                "{mv} {attacker}->{target} leaked sprites or tasks"
            );
        }
    }
