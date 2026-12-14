
    /// Native eligible-map regeneration chooses the whole uncommon tier
    /// for30% of Route20 samples; crossing1500 steps alone never samples.
    #[test]
    fn renewable_hidden_item_respawns() {
        let flag = "FLAG_HIDDEN_ITEM_ROUTE20_STARDUST";
        let mut respawned = false;
        let mut stayed_gone = false;
        for seed in 0..200u32 {
            let mut g = game_on("Route20", 23, 5);
            g.set_flag(flag);
            g.rng = firered_data::EncounterRng::new(seed);
            g.vars.set("VAR_RENEWABLE_ITEM_STEP_COUNTER",1500);
            g.try_regenerate_renewable_items();
            if g.flags.get(flag) == Some(true) {
                stayed_gone = true;
            } else {
                respawned = true;
            }
        }
        assert!(respawned && stayed_gone, "30% roll: both outcomes occur");
    }

    /// The ITEMFINDER key item buzzes for uncollected hidden items in
    /// range and stays silent otherwise (never consumed).
    #[test]
    fn itemfinder_responds_and_stays_silent() {
        let mut g=game_on("Route10",10,18);
        assert!(g.use_bag_item_on_mon("ITEMFINDER",0).is_empty());
        assert_eq!(g.itemfinder_debug()["relative"],serde_json::json!([0,1]));
        let text=field082_finish(&mut g,"Itemfinder responding").join(" ");
        assert!(text.contains("ITEMFINDER's responding"),"{text}");
        let mut g=game_on("PalletTown",8,9);
        assert!(g.use_bag_item_on_mon("ITEMFINDER",0).is_empty());
        let text=field082_finish(&mut g,"Itemfinder no response").join(" ");
        assert!(text.contains("There's no response."),"{text}");
    }

    /// Field poison: 1 HP per *five* steps (`VAR_POISON_STEP_COUNTER`,
    /// field_control_avatar.c:709-732 — the counter wraps 0..4 and only the
    /// wrap hurts); the wipe whites out to the last heal point with the
    /// badge-tier money loss (DoWhiteOut).
    #[test]
    fn field_poison_and_whiteout_chain() {
        let mut g = game_on("Route4", 12, 6);
        let start_money = g.money;
        // Record a heal point via the nurse (Route4 center 1F, walk in).
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "Route4_PokemonCenter_1F");
        g.party[0].hp = 1;
        press(&mut g, GbButton::Up); // face the counter/nurse
        assert!(g.last_heal.is_some(), "nurse heal records the respawn point");
        let heal_point = g.last_heal.clone().unwrap();
        // Poison the lone party mon at 2 HP and walk. The clock bites only
        // when the step counter wraps 4 -> 0, so with it pre-loaded at 3 one
        // step is free and the second is the point.
        g.party[0].status = Some(firered_data::StatusCondition::Poison);
        g.party[0].hp = 2;
        g.vars.set("VAR_POISON_STEP_COUNTER", 3);
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.party[0].hp, 2, "a step short of the wrap is free");
        let before = g.sfx.frame();
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.party[0].hp, 1, "the wrap costs the point");
        // `FldEffPoison_Start` plays its cue on the step that hurts
        // (src/fldeff_poison.c:33-37), and M555 rendered it.
        let cue = g
            .sfx
            .recent()
            .iter()
            .find(|e| e.frame >= before && e.name == "SE_FIELD_POISON")
            .unwrap_or_else(|| {
                panic!(
                    "the poison step's cue: {:?}",
                    g.sfx.recent().iter().map(|e| (e.frame, e.name.as_ref())).collect::<Vec<_>>()
                )
            });
        assert!(firered_data::sfx::se_for(cue.id).is_some(), "it has a sample");
        // Five steps later the next point faints the mon — the whole party
        // wipes, and the port runs the ROM's own chain (M710):
        // `EventScript_FieldPoison` → `TryFieldPoisonWhiteOut` (the faint,
        // its poison cleared, VAR_RESULT TRUE) → `checkmoney` →
        // `Text_WhitedOutLostMoney` → fade → `CB2_WhiteOut`.
        for _ in 0..5 {
            step(&mut g, GbButton::Left, STEP);
        }
        assert_eq!(
            g.script_run.as_ref().map(|r| r.label.as_str()),
            Some("EventScript_FieldPoison"),
            "the field-poison script took over"
        );
        assert_eq!(
            field082_registered_text(&g).unwrap_or_default().trim(),
            "CHARMANDER fainted‥",
            "the ROM's faint box (`gText_PkmnFainted3`, M716)"
        );
        assert_eq!(g.party[0].status, None, "FaintFromFieldPoison clears it");
        // Page the whiteout box like a player and let the scene run out.
        let mut saw_whiteout_text = false;
        for _ in 0..6000 {
            if let Some(t) = field082_registered_text(&g) {
                let poison_chain = g
                    .script_run
                    .as_ref()
                    .map(|r| r.label == "EventScript_FieldPoison")
                    .unwrap_or(false);
                if poison_chain {
                    if t.contains("is out of usable") {
                        assert!(
                            t.contains("panicked and lost ¥"),
                            "with the money the field is about to lose: {t}"
                        );
                        saw_whiteout_text = true;
                    } else {
                        // The faint's own box comes first (M716).
                        assert!(t.trim()=="CHARMANDER fainted‥", "the faint box: {t}");
                    }
                }
                press(&mut g, GbButton::A);
            } else {
                whiteout_recovery_input(&mut g);
            }
            if g.whiteouts > 0
                && g.whiteout_text.is_none() && g.whiteout_recovery_fade.is_none()
                && g.dialogue.is_none()
                && g.script_run.is_none()
            {
                break;
            }
        }
        assert!(saw_whiteout_text, "the field whiteout text ran before the warp");
        assert_eq!(g.map.name(), heal_point.0, "warped to the heal point");
        assert_eq!(g.party[0].hp, g.party[0].max_hp, "party healed");
        assert!(g.money < start_money, "whiteout costs money");
        let expect = start_money - start_money.min(g.party[0].level.max(2) as u32 * 4 * 2);
        assert_eq!(g.money, expect, "badge-0 tier loss");
        // Save/load keeps the heal point.
        let save = g.to_save();
        let mut g3 = FireRedGame::new("Route4").unwrap();
        g3.load_save(&save);
        assert_eq!(g3.last_heal, Some(heal_point));
    }

    /// 场地毒只倒下一只时（`TryFieldPoisonWhiteOut` 走 `VAR_RESULT FALSE`
    /// 那支）：印 `gText_PkmnFainted3` 那句、把它的中毒清掉，**不**白屏
    /// （`EventScript_FieldPoison` 的 `releaseall` + `end`）。
    #[test]
    fn a_poison_faint_that_is_not_a_wipe_only_warns() {
        let mut g = game_on("Route4", 12, 6);
        g.party.push(Mon::new(&g.pokedex, "PIDGEY", 8, &["GUST"]));
        g.party[0].status = Some(firered_data::StatusCondition::Poison);
        g.party[0].hp = 1;
        g.vars.set("VAR_POISON_STEP_COUNTER", 4);
        let whiteouts = g.whiteouts;
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.party[0].hp, 0, "the point landed");
        // The special puts the faint line up as a field box
        // (`ShowFieldMessage(gText_PkmnFainted3)`, M716) and the chain waits
        // for A; `VAR_RESULT FALSE` then takes the script's `releaseall` + end.
        assert_eq!(
            field082_read_text(&mut g, "EventScript_FieldPoison").trim().to_string(),
            "CHARMANDER fainted‥",
            "the faint box"
        );
        assert_eq!(
            g.script_run.as_ref().map(|r| r.label.as_str()),
            Some("EventScript_FieldPoison"),
            "the chain waits behind the box"
        );
        field082_finish(&mut g, "EventScript_FieldPoison");
        assert!(g.native_field_message.hidden(), "the actual box closed");
        assert!(g.script_run.is_none(), "and the chain is through");
        assert_eq!(g.whiteouts, whiteouts, "no whiteout");
        assert_eq!(g.party[0].status, None, "its poison is gone");
        assert_eq!(g.party[1].hp, g.party[1].max_hp, "the healthy one is untouched");
    }

    /// M715：战斗自己的收尾淡出 —— `HandleEndTurn_FinishBattle` 的最后是
    #[test]
    fn wild_victory_music_plays_at_exp_and_map_music_survives_return() {
        let mut g=game_on("Route1",10,6);
        g.party=vec![firered_data::Mon::new(&g.pokedex,"PIDGEOT",30,&["TACKLE"])];
        g.play_special_map_music();
        let map_music=g.sfx.current_bgm().unwrap();
        g.start_wild_battle("RATTATA",2);g.battle.as_mut().unwrap().enemy.hp=1;
        choose_move(&mut g,0);
        g.sfx.clear();let mut cue_frame=None;
        for _ in 0..3000 {
            press(&mut g,GbButton::A);
            if cue_frame.is_none() {
                if let Some(event)=g.sfx.recent().iter().find(|e|e.id==firered_data::sfx::MUS_VICTORY_WILD
                    && e.source==crate::sfx::SfxSource::PlayBgm) {
                    cue_frame=Some(event.frame);
                    let b=g.battle.as_ref().expect("victory theme plays inside battle");
                    assert!(b.message.iter().any(|s|s.contains("EXP. Points!")));
                    assert!(g.battle_exit_fade.is_none(),"music starts before fast exit fade");
                }
            }
            if g.battle.is_none() {break;}
        }
        assert!(g.battle.is_none());assert!(cue_frame.is_some());
        assert_eq!(g.sfx.recent().iter().filter(|e|e.id==firered_data::sfx::MUS_VICTORY_WILD
            && e.source==crate::sfx::SfxSource::PlayBgm).count(),1);
        assert_eq!(g.sfx.current_bgm(),Some(map_music),"Return keeps restored map music");
        assert_eq!(g.field_fade_in,Some(0));
    }

    #[test]
    fn won_battle_finishes_all_evolutions_before_field_return() {
        let mut g=game_on("Route1",10,6);
        let gr=firered_data::Growth::load();
        let mut lead=firered_data::Mon::new(&g.pokedex,"CHARMANDER",15,&["EMBER"]);
        lead.exp=gr.exp_for_level("CHARMANDER",16)-1;
        let mut backup=firered_data::Mon::new(&g.pokedex,"BULBASAUR",15,&["TACKLE"]);
        backup.exp=gr.exp_for_level("BULBASAUR",16)-1;
        backup.held_item=Some("EXP_SHARE".into());
        g.party=vec![lead,backup];
        let map_music=g.special_map_music_id().unwrap();
        g.start_wild_battle("RATTATA",2);
        g.battle.as_mut().unwrap().enemy.hp=1;
        g.vars.set("VAR_RESULT",12345);
        choose_move(&mut g,0);
        for _ in 0..1500 {
            if g.evolution_scene.is_some() {break;}
            press(&mut g,GbButton::A);
        }
        assert!(g.battle_evolution_return.is_some());
        assert!(g.battle.is_none(),"battle graphics are released while saved return is held");
        assert_eq!(g.evolution_scene.as_ref().unwrap().idx,0,"native scans party bits in order");
        assert_eq!(g.party[0].level,16);
        assert_eq!(g.party[1].level,16);
        assert_eq!(g.party[0].species,"CHARMANDER");
        assert!(g.field_fade_in.is_none());
        assert_eq!(g.vars.get("VAR_RESULT"),12345);
        // Event continuation stays parked after battle graphics are freed.
        g.script_run=Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label:"BirthIsland_Harbor_EventScript_Sailor".into(),
            owner:None,
            frames:vec![("EventScript_ReleaseEnd".into(),0)],
            last_trainer:None, text_pointer: None,
            wait:ScriptWait::Battle(String::new()),
            delay:0,
        });
        let start=g.sfx.frame();
        let mut seen=vec![0usize];let mut last=Some(0usize);
        let mut wait_callbacks=0;let mut try_callbacks=0;let mut return_callbacks=0;
        for _ in 0..12000 {
            if g.battle_evolution_return.is_none() {break;}
            assert_eq!(g.vars.get("VAR_RESULT"),12345,"result remains held until ReturnFromBattle");
            assert!(matches!(g.script_run.as_ref().map(|r|&r.wait),Some(ScriptWait::Battle(_))),
                "event continuation waits through every evolution callback");
            assert!(g.field_fade_in.is_none(),"map has not resumed during the queue");

            if let Some(scene)=g.evolution_scene.as_ref() {
                if last!=Some(scene.idx) {seen.push(scene.idx);last=Some(scene.idx);}
            } else {
                let phase=g.battle_evolution_return.as_ref().unwrap().resume;
                match phase {BattleEvolutionResume::Learn=>panic!("fixture has free move slots"),
                    BattleEvolutionResume::Wait=>wait_callbacks+=1,
                    BattleEvolutionResume::TryNext=>try_callbacks+=1,
                    BattleEvolutionResume::Return=>return_callbacks+=1}
                let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
                g.draw(&mut fb);
                assert!(fb.data.chunks_exact(4).all(|p|p==[0,0,0,255]),"callback gaps stay black");
            }
            let mut i=InputState::new();i.begin_frame();
            if g.evolution_scene.as_ref().is_some_and(|s|s.phase==EVO_SET_MON_EVOLVED && s.congrats_waiting()) {
                i.press(GbButton::A);
            }
            g.update(&i);
        }
        assert!(g.battle_evolution_return.is_none());
        assert_eq!(seen,vec![0,1]);
        assert_eq!((wait_callbacks,try_callbacks,return_callbacks),(2,2,1));
        assert_eq!(g.party[0].species,"CHARMELEON");
        assert_eq!(g.party[1].species,"IVYSAUR");
        // Repeating Battle.finish would restore the pre-evolution stats.
        for mon in &g.party {
            let mut expected=mon.clone();gr.recalc_stats(&mut expected,&g.pokedex);
            assert_eq!((mon.max_hp,mon.attack,mon.defense,mon.speed,mon.sp_atk,mon.sp_def),
                (expected.max_hp,expected.attack,expected.defense,expected.speed,expected.sp_atk,expected.sp_def));
        }
        assert_eq!(g.vars.get("VAR_RESULT"),1);
        assert_eq!(g.sfx.recent().iter().filter(|event|event.frame>=start && event.id==map_music
            && event.source==crate::sfx::SfxSource::PlayBgm).count(),2,
            "each no-move evolution restores map music at END, saved Return does not restart it");
        assert_eq!(g.sfx.current_bgm(),Some(map_music));
        assert_eq!(g.field_fade_in,Some(0));
        assert!(g.pending_evolutions.is_empty());
        assert!(matches!(g.script_run.as_ref().map(|r|&r.wait),Some(ScriptWait::Battle(_))));
        idle_frames(&mut g,1);
        assert!(g.script_run.is_none(),"continuation runs after Return publishes the result");
    }

    /// `BeginFastPaletteFade(3)`（交替调色板与完成尾帧）+ `FadeOutMapMusic(5)`
    /// （src/battle_main.c:3884-3886），交接回调之后
    /// `FieldCB_ContinueScriptHandleMusic` 再 `FadeInFromBlack`
    /// （src/field_fadetransition.c:155-161）。
    #[test]
    fn a_battle_fades_out_before_handing_the_field_back() {
        let mut g = game_on("Route1", 10, 6);
        g.pending_encounter = Some(("PIDGEY".to_string(), 2));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        if let Some(b) = g.battle.as_mut() {
            b.enemy.hp = 1;
        }
        choose_move(&mut g, 0);
        // Reach the real End step; freeze the script while exit callbacks run.
        for _ in 0..600 {
            press(&mut g,GbButton::A);
            if g.battle_exit_fade.is_some() {break;}
        }
        assert!(g.battle_exit_fade.is_some());
        g.spawn_camera_object();
        assert!(g.camera_locked);
        // Return must discard battle-era sprite reservations.
        assert!(g.allocate_field_sprite(FieldSpriteOwner::WarpArrow, true).is_some());
        let old_message=g.battle.as_ref().unwrap().message.clone();
        let old_party=g.party.iter().map(|m|(m.hp,m.exp)).collect::<Vec<_>>();
        let old_outcome=g.battle_outcome;
        let box_art=firered_data::battle_bg::healthbox_player();
        for frame in 0..=36u32 {
            let exit=g.battle_exit_fade.as_ref().expect("battle retains fade until Return CB1");
            let bg=(2*(1+(frame+1)/2)).min(32) as u8;
            let obj=(2*(1+frame/2)).min(32) as u8;
            assert_eq!((exit.fade.bg_reduction(),exit.fade.obj_reduction()),(bg,obj),"callback {frame}");
            assert_eq!(exit.fade.active(),frame<35);
            assert_eq!(exit.ready_to_return,frame==36);
            assert_eq!(g.battle.as_ref().unwrap().message,old_message,"exit input cannot advance script text");
            assert_eq!(g.battle_outcome,old_outcome,"result is published by Return, not FreeReset");
            assert_eq!(g.party.iter().map(|m|(m.hp,m.exp)).collect::<Vec<_>>(),old_party);
            assert_eq!(g.fade_level,0.0,"no second whole-screen coefficient fade");
            let config=dotzuki_engine::render_config::RenderConfig::new(240,160);
            let mut raw=FrameBuffer::new(config,Rgba::BLACK);
            g.battle.as_mut().unwrap().draw(&mut raw);
            let mut actual=FrameBuffer::new(config,Rgba::BLACK);g.draw(&mut actual);
            let subtract=|v:u8,n:u8| {let c=(v>>3).saturating_sub(n);(c<<3)|(c>>2)};
            for y in 120..160usize {for x in 0..240usize {
                let at=(y*240+x)*4;
                for c in 0..3 {assert_eq!(actual.data[at+c],subtract(raw.data[at+c],bg),"BG callback {frame},pixel {x},{y}");}
            }}
            // The native healthbox's opaque art is OBJ; its text and HP
            // overlays also use OBJ. Transparent border cells expose BG.
            // The defeated enemy box has been hidden by the faint controller.
            // Check the living player OBJ box, excluding text-window occlusion.
            for y in 0..40usize {
                for x in 0..114usize {
                    if box_art[(y*firered_data::battle_bg::HEALTHBOX_W as usize+x)*4+3]==0 {continue;}
                    let at=((y+72)*240+x+126)*4;
                    for c in 0..3 {assert_eq!(actual.data[at+c],subtract(raw.data[at+c],obj),"OBJ callback {frame},pixel {x},{y}");}
                }
            }
            let mut noise=InputState::new();noise.begin_frame();
            noise.press(GbButton::A);noise.press(GbButton::B);noise.press(GbButton::Start);noise.press(GbButton::Right);
            g.update(&noise);
        }
        assert!(g.battle_exit_fade.is_none());
        assert!(g.battle.is_none(), "then the field came back");
        assert!(!g.camera_locked);
        assert_eq!(g.camera_followed_sprite, g.object_sprite_id(ObjectSlotOwner::Player));
        assert_eq!(g.field_sprite_slots.iter().filter(|s| **s == Some(FieldSpriteOwner::WarpArrow)).count(), 1);
        assert!(g.camera_on_map("Route1").is_some(), "return changes tracking, not event identity");
        assert_eq!(g.field_fade_in, Some(0), "with `FadeInFromBlack`");
        assert!(g.fade_level > 0.9, "from black: {}", g.fade_level);
        for _ in 0..FIELD_FADE_IN_FRAMES {
            idle_frames(&mut g, 1);
        }
        assert!(g.field_fade_in.is_none(), "the fade-in ran out");
        assert_eq!(g.fade_level, 0.0, "fully faded in");
    }

    /// M712：`CB2_WhiteOut` 的头 120 帧 —— 屏幕全黑、场地锁住、钱还没扣，
    /// 数满才 `DoWhiteOut`（扣钱、回复、传送、醒来语；src/overworld.c:1547）。
    #[test]
    fn the_whiteout_holds_a_black_screen_first() {
        let mut g = game_on("Route4", 12, 6);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "Route4_PokemonCenter_1F");
        g.party[0].hp = 1;
        let money = g.money;
        g.whiteout();
        assert_eq!(
            g.whiteout_blackout,
            Some(CB2_WHITEOUT_FRAMES),
            "120 frames of black"
        );
        assert!(g.script_lock, "`FieldCB_RushInjuredPokemonToCenter` locks the field");
        let tile = g.actor.tile();
        press(&mut g, GbButton::Right);
        assert_eq!(g.actor.tile(), tile, "nothing moves during the hold");
        for _ in 0..CB2_WHITEOUT_FRAMES - 2 {
            idle_frames(&mut g, 1);
        }
        assert!(g.whiteout_blackout.is_some(), "still black one frame short");
        assert_eq!(g.money, money, "the money is untouched during the hold");
        assert_eq!(g.whiteouts, 0, "and the whiteout has not happened yet");
        idle_frames(&mut g, 2);
        assert!(g.whiteout_blackout.is_none(), "the hold ran out");
        assert_eq!(g.whiteouts, 1, "then `DoWhiteOut` runs");
        assert!(g.money < money, "and charges the loss");
        assert!(g.whiteout_text.is_some(), "with the wake-up message after it");
    }

    /// 踏进实验室的那一下由地图脚本接手，而不是手写重建：
    /// `PalletTown_ProfessorOaksLab_OnFrame` 看
    /// M882：端口的"镜头更新重生成对象"**故意只做脚本那一半**（M859），这条
    /// 单测把这件事钉住——自由走动不会让被 `removeobject` 拿掉的对象回来，
    /// 而规则本身（`respawn_objects`）跑一次就会。
    ///
    /// 真机的调用点（M882 核实，见 `docs/regression-m882/notes.md`）：
    /// `TrySpawnObjectEvents` 一共三处——进图两处（`InitObjectEventsLink`
    /// src/overworld.c:2130、`InitObjectEventsLocal` :2147）与**镜头跨过 16 px 格**
    /// 那一处（`UpdateObjectEventsForCameraUpdate` src/event_object_movement.c:2349,
    /// 由 `CameraUpdate` src/field_camera.c:409-413 在 `deltaX/deltaY != 0` 时调，
    /// 而 `CameraUpdate` 是 `OverworldBasic`（src/overworld.c:1465）每帧都跑的）。
    /// 也就是说真机自由走动时**确实**会重跑这条规则（每走一格一次，不是每帧），
    /// 端口曾为行走器绕过它；现恢复原版行为，行走器须处理重新出现的NPC。
    #[test]
    fn free_steps_respawn_unflagged_removed_objects_like_native_camera_update() {
        let mut g = game_on("MtMoon_B2F", 13, 12);
        let tile = (13, 11);
        assert!(on_field(&g).any(|n| n.tile() == tile), "MIGUEL stands there");
        g.remove_object("LOCALID_MIGUEL");
        // 他的 template 没有旗标（`removeobject` 也就没有旗子可立），所以真机
        // 的 `TrySpawnObjectEvents` 下一次镜头更新就会把他放回来。
        assert_eq!(g.flags.get("FLAG_HIDE_MIGUEL"), None, "no flag on the template");
        // 走廊在 (13,12)…(13,16) 之间是通的，往下走再原路回来：这样"走动了"
        // 这条断言在两种写法下都成立，红的一定是"他回来了"那一条。
        for _ in 0..4 {
            step(&mut g, GbButton::Down, STEP);
            step(&mut g, GbButton::Up, STEP);
        }
        assert_eq!(g.actor.tile(), (13, 12), "the walk really ran");
        assert!(
            on_field(&g).any(|n| n.local_id.as_deref() == Some("LOCALID_MIGUEL")),
            "native camera update restores an unflagged nearby template"
        );
        // 规则本身没问题：`respawn_objects` 一跑他就回来（脚本那半的那条路在
        // `lab_entry_scene_runs_the_onframe_choose_starter` 里）。
        g.respawn_objects();
        assert!(
            on_field(&g).any(|n| n.tile() == tile),
            "the rule puts the missing template back"
        );
    }

    /// `VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB` 是 1 就起
    /// `ChooseStarterScene` —— OAK 从里屋走到桌前、`removeobject` 退场，
    /// 玩家被 `applymovement LOCALID_PLAYER` 领到球排前，对手原地跺脚，
    /// 三段台词之后把变量推到 2（data/maps/PalletTown_ProfessorOaksLab/
    /// scripts.inc:47-93）。
    #[test]
    fn lab_entry_scene_runs_the_onframe_choose_starter() {
        let mut g = game_on("PalletTown_ProfessorOaksLab", 6, 12);
        g.vars.set("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB", 1);
        let mut lines: Vec<String> = Vec::new();
        for _ in 0..4000 {
            if let Some(text) = field082_text_now(&g) {
                if lines.last() != Some(&text) { lines.push(text); }
            }
            if g.script_run.is_none() && g.actor.tile() == (6,4)
                && g.vars.get("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB") == 2
            { break; }
            scene_text_step(&mut g);
        }
        assert!(g.script_run.is_none(), "the scene ran to its `end`");
        assert_eq!(
            g.actor.tile(),
            (6, 4),
            "the player was led up to the balls: applymovement LOCALID_PLAYER \
             moves the player even under `lockall`"
        );
        assert_eq!(
            g.vars.get("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB"),
            2,
            "the scene hands the map over to the ball choice"
        );
        // `removeobject` takes him off the field *and* raises his
        // `FLAG_HIDE_OAK_IN_HIS_LAB`; the scene's own `clearflag` two
        // statements later clears it again, and the camera update that comes
        // with the scene's `applymovement LOCALID_PLAYER` re-runs the spawn
        // rule (`TrySpawnObjectEvents`, src/event_object_movement.c:1792-1813)
        // — so the ROM has him standing on his new template tile by the end
        // (M859: the port used to lose him here, and the starter scene's
        // frame showed it).
        let oak = g
            .npcs
            .iter()
            .find(|n| n.local_id.as_deref() == Some("LOCALID_OAKS_LAB_PROF_OAK"))
            .expect("the `clearflag` handed OAK back to the field");
        assert_eq!(
            (oak.tile().0, oak.tile().1),
            (6, 3),
            "…at the tile the scene's `setobjectxyperm` named"
        );
        assert!(
            lines.iter().any(|l| l.contains("fed up with waiting")),
            "the rival is fed up: {lines:?}"
        );
        assert!(
            lines.iter().any(|l| l.contains("Go on, choose!")),
            "and OAK offers the three: {lines:?}"
        );
    }

    fn whiteout_recovery_input(g: &mut FireRedGame) {
        if g.whiteout_text.as_ref().is_some_and(|text|
            text.debug()["printer"]["waiting_new_ab"] == true)
        { press(g, GbButton::A); } else { idle_frames(g, 1); }
    }

    /// `whiteout()` only enters `CB2_WhiteOut`'s 120-frame black hold (M712);
    /// a test that wants the wake-up runs the hold out first.
    fn whiteout_now(g: &mut FireRedGame) {
        g.whiteout();
        for _ in 0..CB2_WHITEOUT_FRAMES {
            if g.whiteout_blackout.is_none() {
                break;
            }
            idle_frames(g, 1);
        }
        assert!(g.whiteout_blackout.is_none(), "the black hold ran out");
    }

    /// M705：白屏醒来的那一刻 —— `SetWhiteoutRespawnWarpAndHealerNpc`
    /// （src/heal_location.c:80-120）把玩家放在**中心自己的那块砖**上（普通
    /// 中心是 (7,4)，柜台前），并把值班 NPC 的 localId 写进
    /// `gSpecialVar_LastTalked`；`Task_RushInjuredPokemonToCenter`
    /// （src/field_screen_effect.c:387-449）在黑屏上打完那句恢复语才放行
    /// （`canABSpeedUpPrint = FALSE`，原文末尾 `\p` 仍需按键），玩家随后转向北。
    #[test]
    fn the_whiteout_wake_up_holds_the_field_for_its_message() {
        let mut g = game_on("Route4", 12, 6);
        // Heal at the Route 4 centre so the respawn row is that centre's.
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "Route4_PokemonCenter_1F");
        g.party[0].hp = 1;
        press(&mut g, GbButton::Up);
        assert!(g.last_heal.is_some(), "the nurse records the respawn point");
        g.money = 3000;
        g.teleport(5, 4);
        whiteout_now(&mut g);

        // The ROM's own tile, not wherever the player happened to stand.
        assert_eq!(g.actor.tile(), (7, 4), "in front of the counter");
        assert_eq!(
            g.last_talked_object.as_deref(),
            Some("LOCALID_ROUTE4_NURSE"),
            "the healer takes the party (gSpecialVar_LastTalked)"
        );
        let wake = g.whiteout_text.as_ref().expect("the wake-up message is up");
        let (frame, text) = (wake.frame, wake.text.clone());
        assert!(frame <= 1, "the printer starts on the warp's own frame: {frame}");
        assert!(
            text.contains("scurried to a POKéMON CENTER"),
            "the centre wording: {text:?}"
        );
        assert!(field082_registered_text(&g).is_none(), "it is the task's own window, not a msgbox");

        // The field is held while it prints, and no press skips it.
        let held = g.actor.tile();
        press(&mut g, GbButton::Right);
        assert_eq!(g.actor.tile(), held, "the message holds the player");
        assert!(g.whiteout_text.is_some(), "and a press does not skip it");

        // Printing cannot be sped up, but the terminal paragraph waits for A/B.
        let frames = text.chars().count() as u32 * 4 + 16;
        for _ in 0..frames {
            if g.whiteout_text.is_none() {
                break;
            }
            idle_frames(&mut g, 1);
        }
        assert!(g.whiteout_text.is_some(), "the paragraph must not auto-dismiss");
        assert_eq!(g.whiteout_text.as_ref().unwrap().debug()["printer"]["waiting_new_ab"], true);
        press(&mut g, GbButton::A);
        idle_frames(&mut g, 2); // EOS/turn and the following remove/fade task
        assert!(g.whiteout_text.is_none(), "the message finished");
        assert!(g.whiteout_recovery_fade.is_some() && g.script_lock);
        assert!(g.script_run.is_none(), "healer script must wait for the fade");
        assert_eq!(g.fade_level, 1.0);
        let held = g.actor.tile();
        for _ in 0..32 {
            press(&mut g, GbButton::Right);
            assert_eq!(g.actor.tile(), held, "fade owns input");
        }
        assert!(g.whiteout_recovery_fade.is_none());
        assert_eq!(g.fade_level, 0.0, "field is visible before the heal scene");
        assert_eq!(g.actor.facing(), Direction::Up, "DIR_NORTH");
        // …and the field belongs to the nurse's scene now (M706): the run is
        // the ROM's own `EventScript_AfterWhiteOutHeal`, aimed at the healer.
        assert_eq!(
            g.script_run.as_ref().map(|r| r.label.as_str()),
            Some("EventScript_AfterWhiteOutHeal"),
            "the wake-up script took over"
        );
        assert!(g.script_run.as_ref().unwrap().owner.is_some(), "with the healer as owner");
        settle_script_opening(&mut g);
        assert!(
            field082_registered_text(&g).unwrap_or_default().contains("First, you should restore"),
            "its first box"
        );
    }

    /// M706：`EventScript_AfterWhiteOutHeal`（data/scripts/white_out.inc:1-21）
    /// 由引擎起跑 —— 白屏醒来后护士接过队伍：`Text_FirstShouldRestoreMonsHealth`
    /// → `EventScript_PkmnCenterNurse_TakeAndHealPkmn`（转身 + 治疗动画 +
    /// "Thank you for waiting"）→ 未过 Brock 的
    /// `Text_MonsHealedShouldBuyPotions` → 鞠躬 → `fadedefaultbgm` + `releaseall`
    /// + `end`。
    #[test]
    fn the_wake_up_scene_runs_the_nurses_heal_chain() {
        let mut g = game_on("Route4", 12, 6);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "Route4_PokemonCenter_1F");
        g.party[0].hp = 1;
        press(&mut g, GbButton::Up);
        whiteout_now(&mut g);
        for _ in 0..2000 {
            if g.whiteout_text.is_none() && g.whiteout_recovery_fade.is_none() {
                break;
            }
            whiteout_recovery_input(&mut g);
        }
        assert!(g.script_run.is_some(), "the wake-up scene runs");
        let mut saw_heal = false;
        let mut lines: Vec<String> = Vec::new();
        for _ in 0..4000 {
            if let Some(t) = field082_registered_text(&g) {
                if lines.last().map(|l| *l != t).unwrap_or(true) {
                    lines.push(t);
                }
                press(&mut g, GbButton::A);
            } else {
                idle_frames(&mut g, 4);
            }
            if g.poke_heal.is_some() {
                saw_heal = true;
            }
            if g.script_run.is_none() && g.dialogue.is_none() {
                break;
            }
        }
        let joined = lines.join(" | ");
        assert!(g.script_run.is_none(), "the scene ended: {joined}");
        assert!(saw_heal, "the heal animation ran: {joined}");
        assert!(joined.contains("First, you should restore"), "{joined}");
        assert!(
            joined.contains("buy some POTIONS"),
            "the pre-Brock line (`call_if_unset FLAG_DEFEATED_BROCK`): {joined}"
        );
        assert!(!g.script_lock, "releaseall gives the field back");
        assert_eq!(g.party[0].hp, g.party[0].max_hp, "the party is fit");

        // Past Brock the same scene ends on `Text_MonsHealed` instead
        // (`call_if_set FLAG_DEFEATED_BROCK`).
        let mut g = game_on("Route4", 12, 6);
        step(&mut g, GbButton::Up, STEP);
        g.set_flag("FLAG_DEFEATED_BROCK");
        g.whiteout();
        whiteout_now(&mut g);
        for _ in 0..2000 {
            if g.whiteout_text.is_none() && g.whiteout_recovery_fade.is_none() {
                break;
            }
            whiteout_recovery_input(&mut g);
        }
        let mut lines: Vec<String> = Vec::new();
        for _ in 0..4000 {
            if let Some(t) = field082_registered_text(&g) {
                if lines.last().map(|l| *l != t).unwrap_or(true) {
                    lines.push(t);
                }
                press(&mut g, GbButton::A);
            } else {
                idle_frames(&mut g, 4);
            }
            if g.script_run.is_none() && g.dialogue.is_none() {
                break;
            }
        }
        let joined = lines.join(" | ");
        assert!(
            joined.contains("We hope you excel"),
            "the after-Brock line (`Text_MonsHealed`): {joined}"
        );
        assert!(
            !joined.contains("buy some POTIONS"),
            "and not the pre-Brock one: {joined}"
        );
    }

    /// M707：护士的鞠躬 —— `Movement_Bow`（`nurse_joy_bow` + `delay_4` +
    /// `step_end`，data/scripts/pkmn_center_nurse.inc:63-66）让对象朝南播
    /// `sAnim_NurseBow`：站立 8 帧 → "低头"那张（护士 pic 9 = 她的 sheet 末帧，
    /// docs/regression-m652）32 帧 → 站立 8 帧，共 48 帧。
    #[test]
    fn the_nurses_bow_plays_its_three_beats() {
        let mut g = game_on("Route4_PokemonCenter_1F", 7, 4);
        let nurse = g
            .npcs
            .iter()
            .position(|n| n.local_id.as_deref() == Some("LOCALID_ROUTE4_NURSE"))
            .expect("the nurse is on the scene");
        let sheet_name = g.npcs[nurse].sprite_name.clone();
        let sheet_frames = g
            .sprites
            .iter()
            .find(|(name, _)| *name == sheet_name)
            .map(|(_, s)| s.frames())
            .expect("her sheet is loaded");
        let bow = sheet_frames - 1;
        let (idle, _, _, _) = facing_frames(Direction::Down);
        // The frame her sheet is showing this instant (the borrow stays local
        // so the frame loop below can keep stepping the game).
        let drawn = |g: &FireRedGame| {
            let sheet = &g
                .sprites
                .iter()
                .find(|(name, _)| *name == sheet_name)
                .expect("her sheet")
                .1;
            g.npc_sheet_frame(&g.npcs[nurse], sheet)
        };

        // `applymovement VAR_LAST_TALKED, Movement_Bow`, the nurse as owner.
        g.last_talked_object = Some("LOCALID_ROUTE4_NURSE".into());
        let run = ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: format!("{}_EventScript_Nurse", g.map.name()),
            owner: Some(nurse),
            frames: vec![("bow".to_string(), 0)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        };
        g.script_run = Some(run);
        // Drive the statement straight (`applymovement` + `waitmovement` are
        // the script's own two steps here).
        g.run_stmt_stub("applymovement", vec!["VAR_LAST_TALKED", "Movement_Bow"]);
        assert_eq!(
            g.npcs[nurse].facing,
            Direction::Down,
            "`StartSpriteAnimInDirection(…, DIR_SOUTH, …)`"
        );
        assert!(g.npcs[nurse].bow.is_some(), "the bow started");
        assert_eq!(drawn(&g), (idle, false), "the first beat stands");

        // The middle beat is the bow image.
        for _ in 0..firered_data::movement::NURSE_BOW_STAND_FRAMES {
            idle_frames(&mut g, 1);
        }
        assert_eq!(drawn(&g).0, bow, "the bow image is her sheet's last frame");
        // …and 32 frames later it is over, standing again.
        for _ in 0..firered_data::movement::NURSE_BOW_DOWN_FRAMES {
            idle_frames(&mut g, 1);
        }
        assert_eq!(drawn(&g), (idle, false), "back to standing");
        for _ in 0..firered_data::movement::NURSE_BOW_STAND_FRAMES + 1 {
            idle_frames(&mut g, 1);
        }
        assert_eq!(g.npcs[nurse].bow, None, "the bow is done (48 frames)");
    }

    /// The house row wakes the player on the bed tile (8,5) with MOM as the
    /// healer, and the wording is the at-home one
    /// (`gText_PlayerScurriedBackHome`, src/strings.c:962).
    #[test]
    fn a_whiteout_at_home_uses_the_house_tile_and_wording() {
        let mut g = game_on("PalletTown", 6, 8);
        assert_eq!(
            g.last_heal.as_ref().map(|(m, ..)| m.as_str()),
            Some("PalletTown_PlayersHouse_1F")
        );
        g.party[0].hp = 1;
        whiteout_now(&mut g);
        assert_eq!(g.actor.tile(), (8, 5), "the house's own bed tile");
        assert_eq!(g.last_talked_object.as_deref(), Some("LOCALID_MOM"));
        let text = g.whiteout_text.as_ref().expect("the message is up").text.clone();
        assert!(
            text.contains("scurried back home"),
            "the at-home wording: {text:?}"
        );
        // M708: at home the wake-up hands the party to MOM, not the nurse
        // (`Task_RushInjuredPokemonToCenter`'s state 6 →
        // `EventScript_AfterWhiteOutMomHeal`, src/field_screen_effect.c:448).
        for _ in 0..2000 {
            if g.whiteout_text.is_none() && g.whiteout_recovery_fade.is_none() {
                break;
            }
            whiteout_recovery_input(&mut g);
        }
        assert_eq!(
            g.script_run.as_ref().map(|r| r.label.as_str()),
            Some("EventScript_AfterWhiteOutMomHeal"),
            "mom's own scene"
        );
        let mut lines: Vec<String> = Vec::new();
        for _ in 0..4000 {
            if let Some(t) = field082_registered_text(&g) {
                if lines.last().map(|l| *l != t).unwrap_or(true) {
                    lines.push(t);
                }
                press(&mut g, GbButton::A);
            } else {
                idle_frames(&mut g, 4);
            }
            if g.script_run.is_none() && g.dialogue.is_none() {
                break;
            }
        }
        let joined = lines.join(" | ");
        assert!(g.script_run.is_none(), "the scene ended: {joined}");
        assert!(joined.contains("Welcome home"), "mom greets: {joined}");
        assert!(
            joined.contains("POTIONS"),
            "and explains HP/POTIONS (`Text_MomExplainHPGetPotions`): {joined}"
        );
        assert!(!g.script_lock, "releaseall");
    }

    /// The walkability grid gives ledges their own char instead of folding
    /// them into `#`: a ledge is `is_blocked` (nothing can walk onto it), so
    /// a driver could not tell a hop from a wall. Route 4's descent from the
    /// Mt Moon door down to the Cerulean road is a hop, and M590's harness
    /// has to plan it.
    #[test]
    fn the_grid_shows_ledges_as_their_own_char() {
        let g = game_on("Route4", 19, 6);
        let snap = g.debug_map_snapshot();
        let rows: Vec<&str> = snap["grid"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r.as_str().unwrap())
            .collect();
        assert!(
            rows.iter().any(|r| r.contains('l')),
            "Route 4's ledges must show as 'l': {rows:?}"
        );
    }

    /// Day-Care: deposit the last mon, steps become EXP on pickup
    /// (daycare.c:520), fee `100 + 100 * levels` (`GetDaycareCostForSelectedMon`,
    /// :578-587). Route 5's corpus script has its own test (M768); this one
    /// drives the **hand-written** counter routine the Four Island day care
    /// still falls back on.
    #[test]
    fn daycare_deposit_levels_and_pickup() {
        let mut g = game_on("FourIsland_PokemonDayCare", 6, 6);
        // Need a second mon to deposit (the day care keeps one slot).
        g.party.push(firered_data::Mon::new(&g.pokedex, "PIDGEY", 5, &["TACKLE"]));
        g.daycare_interact(); // deposit the last party mon
        assert!(g.daycare_four_island.is_some(), "mon deposited");
        assert_eq!(g.party.len(), 1, "last mon boarded");
        let species = g.daycare_four_island.as_ref().unwrap().mon.species.clone();
        // Every completed step stores one potential EXP point.
        g.daycare_step_tick();
        g.daycare_step_tick();
        assert_eq!(g.daycare_four_island.as_ref().unwrap().steps, 2);
        // Force 250 stored steps: exp 135 + 250 = 385 → level 8 for a
        // MEDIUM_SLOW Pidgey (lv8 needs 314, lv9 needs 419): 3 levels,
        // 100 + 100 * 3 = ¥400.
        g.daycare_four_island.as_mut().unwrap().steps = 250;
        g.daycare_interact();
        assert!(g.daycare_four_island.is_none(), "picked up");
        assert_eq!(g.party.len(), 2);
        assert_eq!(g.money, 3000 - 400, "100 + 100 * 3 levels");
        let mon = g.party.last().unwrap();
        assert_eq!(mon.species, species);
        assert_eq!(mon.level, 8, "3 levels from 5");
        assert_eq!(mon.exp, 385, "steps carried into exp");
        // Save/load keeps the day-care slot.
        let mut g2 = game_on("FourIsland_PokemonDayCare", 6, 6);
        g2.daycare_four_island = Some(firered_data::DaycareSlot {
            mail: None,
            mon: firered_data::Mon::new(&g2.pokedex, "PIDGEY", 5, &["TACKLE"]),
            steps: 12,
        });
        let save = g2.to_save();
        let mut g3 = FireRedGame::new("FourIsland_PokemonDayCare").unwrap();
        g3.load_save(&save);
        assert_eq!(g3.daycare_four_island.as_ref().unwrap().steps, 12);
    }

    /// The original ferry is an interaction with the sailor, never a warp
    /// hidden on an unrelated dock tile. These fixtures deliberately have
    /// neither Celio's Tri Pass scene nor the postgame Rainbow Pass scene.
    #[test]
    fn ferry_unlicensed_dock_tiles_do_not_cross_to_sevii() {
        for (map, x, y, direction) in [
            ("VermilionCity", 14, 34, GbButton::Right),
            ("VermilionCity", 14, 33, GbButton::Down),
            ("VermilionCity", 13, 33, GbButton::Down),
            ("OneIsland_Harbor", 2, 3, GbButton::Right),
            ("TwoIsland_Harbor", 14, 3, GbButton::Right),
            ("ThreeIsland_Harbor", 1, 3, GbButton::Left),
            ("ThreeIsland_Harbor", 13, 3, GbButton::Right),
            ("FourIsland_Harbor", 1, 3, GbButton::Right),
            ("FiveIsland_Harbor", 13, 3, GbButton::Right),
            ("NavelRock_Harbor", 1, 3, GbButton::Left),
            ("BirthIsland_Harbor", 1, 3, GbButton::Left),
        ] {
            for licensed in [false, true] {
                let mut g = game_on(map, x, y);
                if licensed {
                    g.vars.set("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F", 5);
                    for item in ["TRI_PASS", "RAINBOW_PASS", "MYSTIC_TICKET", "AURORA_TICKET"] { g.bag.add(item, 1); }
                    g.set_flag("FLAG_ENABLE_SHIP_NAVEL_ROCK");
                    g.set_flag("FLAG_ENABLE_SHIP_BIRTH_ISLAND");
                } else {
                    assert_eq!(g.vars.get("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F"), 0);
                    assert_eq!(g.bag.count("TRI_PASS"), 0);
                    assert_eq!(g.bag.count("RAINBOW_PASS"), 0);
                }
                step(&mut g, direction, STEP);
                assert_eq!(g.map.name(), map,
                    "{map} ({x},{y}) must not bypass the sailor (licensed={licensed})");
                assert!(g.script_overlay.is_none(), "walking does not launch a ferry");
            }
        }
    }

    #[test]
    fn ferry_native_vermilion_sailor_requires_celio_scene() {
        let mut g = game_on("VermilionCity", 24, 32);
        // The S.S. Anne has departed, but Celio has not handed over the pass.
        g.vars.set("VAR_MAP_SCENE_VERMILION_CITY", 3);
        g.set_player_facing(Direction::Down);
        field029_tap(&mut g, GbButton::A);
        let said = field029_scene_done(&mut g, "unlicensed Vermilion sailor returns to field");
        assert!(said.iter().any(|text| text.contains("ship set sail")), "{said:?}");
        assert_eq!(g.map.name(), "VermilionCity");
        assert!(g.multichoice.is_none() && g.script_overlay.is_none());
        assert_eq!(g.vars.get("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F"), 0);
    }

    /// The reference ROM is FireRed BPRE revision 0. The later Switch-only
    /// REVISION >= 0xA ticket distribution is not part of its Hall of Fame.
    #[test]
    fn ferry_revision_zero_hall_of_fame_does_not_distribute_event_tickets() {
        let mut g = game_on("PokemonLeague_HallOfFame", 6, 6);
        g.enter_hall_of_fame();
        assert!(g.has_flag("FLAG_SYS_GAME_CLEAR"));
        assert!(g.party[0].champion_ribbon);
        for item in ["MYSTIC_TICKET", "AURORA_TICKET"] {
            assert_eq!(g.bag.count(item), 0, "revision 0 Hall of Fame does not give {item}");
        }
        for flag in ["FLAG_RECEIVED_MYSTIC_TICKET", "FLAG_RECEIVED_AURORA_TICKET",
            "FLAG_ENABLE_SHIP_NAVEL_ROCK", "FLAG_ENABLE_SHIP_BIRTH_ISLAND"] {
            assert!(!g.has_flag(flag), "revision 0 Hall of Fame does not set {flag}");
        }
    }

    #[test]
    fn ferry_native_tri_pass_sailor_round_trip() {
        let mut g = game_on("VermilionCity", 24, 32);
        g.vars.set("VAR_MAP_SCENE_VERMILION_CITY", 3);
        g.vars.set("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F", 1);
        g.vars.set("VAR_MAP_SCENE_CINNABAR_ISLAND", 4);
        g.bag.add("TRI_PASS", 1);
        g.set_player_facing(Direction::Down);
        field029_tap(&mut g, GbButton::A);
        field029_multichoice(&mut g, "Vermilion physical sailor Tri Pass list");
        assert_eq!(g.multichoice.as_ref().unwrap().rows(),
            ["ONE ISLAND", "TWO ISLAND", "THREE ISLAND", "EXIT"]);
        assert_eq!(g.vars.get("VAR_0x8004"), 0);
        field029_tap(&mut g, GbButton::A);
        field029_drive_until(&mut g, "Tri Pass voyage reaches One Island", |g|
            g.map.name() == "OneIsland_Harbor");
        assert_eq!(g.actor.tile(), (8, 5), "original sSeag dock");
        assert_eq!(g.vars.get("VAR_0x8006"), 1);
        field029_scene_done(&mut g, "One Island arrival releases the field");
        g.set_player_facing(Direction::Down);
        field029_tap(&mut g, GbButton::A);
        field029_multichoice(&mut g, "One Island physical sailor return list");
        assert_eq!(g.multichoice.as_ref().unwrap().rows(),
            ["VERMILION", "TWO ISLAND", "THREE ISLAND", "EXIT"]);
        field029_tap(&mut g, GbButton::A);
        field029_drive_until(&mut g, "Tri Pass return reaches Vermilion", |g|
            g.map.name() == "VermilionCity");
        assert_eq!(g.actor.tile(), (23, 32), "original sSeag return dock");
        assert_eq!(g.vars.get("VAR_0x8006"), 0);
        field029_scene_done(&mut g, "Vermilion return releases the field");
        assert_eq!(g.bag.count("TRI_PASS"), 1);
    }

    /// First-time access starts at the state Blaine's actual defeat script
    /// writes. Walk out of his Gym; Bill's map scene, boat, One Island arrival
    /// and Celio meeting must supply the pass without a Vermilion shortcut.
    #[test]
    fn ferry_first_cinnabar_bill_trip_reaches_celio_and_receives_tri_pass() {
        let mut g = game_on("CinnabarIsland_Gym", 25, 22);
        g.defeated_trainers.push("LEADER_BLAINE".into());
        g.set_flag("FLAG_BADGE07_GET");
        g.set_flag("FLAG_HIDE_POKEMON_MANSION_B1F_SECRET_KEY");
        g.bag.add("SECRET_KEY", 1);
        g.vars.set("VAR_MAP_SCENE_CINNABAR_ISLAND", 1);
        g.clear_flag("FLAG_HIDE_CINNABAR_BILL");
        assert_eq!(g.bag.count("TRI_PASS"), 0);
        assert_eq!(g.vars.get("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F"), 0);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "CinnabarIsland");
        field029_choice(&mut g, "Bill's first post-Blaine invitation");
        field029_tap(&mut g, GbButton::A);
        let said = field029_drive_until(&mut g, "Bill and Celio complete the first Sevii introduction", |g|
            g.map.name() == "OneIsland_PokemonCenter_1F"
                && g.vars.get("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F") == 1
                && g.script_run.is_none() && g.dialogue.is_none());
        assert!(said.iter().any(|text| text.contains("CELIO")), "{said:?}");
        assert!(said.iter().any(|text| text.contains("METEORITE")), "{said:?}");
        assert_eq!(g.vars.get("VAR_MAP_SCENE_CINNABAR_ISLAND"), 2);
        assert_eq!(g.vars.get("VAR_MAP_SCENE_ONE_ISLAND_HARBOR"), 3);
        assert_eq!(g.bag.count("TRI_PASS"), 1);
        assert_eq!(g.bag.count("METEORITE"), 1);
        assert!(g.has_flag("FLAG_SYS_SEVII_MAP_123"));
        assert!(g.has_flag("FLAG_SYS_PC_STORAGE_DISABLED"));
        assert!(!g.has_flag("FLAG_SYS_GAME_CLEAR"), "this is the pre-League detour");
        assert_eq!(g.bag.count("RAINBOW_PASS"), 0);
    }

    // Drive the actual object interaction and its original menu. No script
    // context, destination special or ferry overlay is installed by the test.
    fn ferry_test_sail_from_sailor(g: &mut FireRedGame, destination: &str, expected_map: &str) {
        field029_scene_done(g, "previous voyage released the field");
        g.set_player_facing(Direction::Down);
        field029_tap(g, GbButton::A);
        field029_drive_until(g, "physical harbor sailor opens destinations", |g|
            g.multichoice.is_some() || g.script_overlay_kind() == Some("seagallop"));
        let mut selected = false;
        for _ in 0..2 {
            let page = g.multichoice.as_ref().and_then(|m|m.seagallop_page);
            let rows:Vec<String> = if let Some(menu) = &g.multichoice {
                menu.rows().into_iter().map(str::to_string).collect()
            } else {
                g.seagallop_rows_for_test(page.expect("original destination list"))
            };
            let choice = rows.iter().position(|row| row == destination);
            let row = choice.unwrap_or_else(|| rows.iter().position(|row| row == "OTHER")
                .expect("destination must be on this original page or its OTHER page"));
            for _ in 0..row { field029_tap(g, GbButton::Down); }
            field029_tap(g, GbButton::A);
            if choice.is_some() { selected = true; break; }
            field029_drive_until(g, "original OTHER destination page", |g|
                g.multichoice.as_ref().and_then(|m|m.seagallop_page).is_some_and(|next|Some(next)!=page));
        }
        assert!(selected, "destination {destination} must be selectable");
        field029_drive_until(g, "selected ferry reaches the original destination", |g|g.map.name() == expected_map);
        field029_scene_done(g, "destination arrival releases the field");
    }

    /// Original Tri Pass sailors: Vermilion -> One -> Two -> Three -> One.
    #[test]
    fn seagallop_island_network() {
        let mut g = game_on("VermilionCity", 24, 32);
        g.vars.set("VAR_MAP_SCENE_VERMILION_CITY", 3);
        g.vars.set("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F", 1);
        g.vars.set("VAR_MAP_SCENE_CINNABAR_ISLAND", 4);
        g.bag.add("TRI_PASS", 1);
        for (label, map) in [("ONE ISLAND", "OneIsland_Harbor"), ("TWO ISLAND", "TwoIsland_Harbor"),
            ("THREE ISLAND", "ThreeIsland_Harbor"), ("ONE ISLAND", "OneIsland_Harbor")] {
            ferry_test_sail_from_sailor(&mut g, label, map);
            assert_eq!(g.actor.tile(), (8, 5), "{map} original dock");
        }
    }

    /// The Rainbow Pass's original OTHER page reaches the eastern islands.
    #[test]
    fn seagallop_four_five() {
        let mut g = game_on("ThreeIsland_Harbor", 8, 5);
        g.vars.set("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F", 5);
        g.vars.set("VAR_MAP_SCENE_CINNABAR_ISLAND", 4);
        g.bag.add("RAINBOW_PASS", 1);
        for (label, map) in [("FOUR ISLAND", "FourIsland_Harbor"), ("FIVE ISLAND", "FiveIsland_Harbor"),
            ("SIX ISLAND", "SixIsland_Harbor"), ("SEVEN ISLAND", "SevenIsland_Harbor"),
            ("THREE ISLAND", "ThreeIsland_Harbor")] {
            ferry_test_sail_from_sailor(&mut g, label, map);
            assert_eq!(g.actor.tile(), (8, 5), "{map} original dock");
        }
        // Keep the original harbor-to-town and front-door coverage. These
        // are returning visitors; the first-arrival rival scene has its own
        // story fixture rather than interrupting the doorway assertions.
        let mut returning = game_on("FourIsland_Harbor", 8, 3);
        returning.vars.set("VAR_MAP_SCENE_FOUR_ISLAND", 1);
        returning.set_flag("FLAG_HIDE_FOUR_ISLAND_RIVAL");
        step(&mut returning, GbButton::Up, STEP);
        assert_eq!(returning.map.name(), "FourIsland");
        returning.teleport(33, 24);
        step(&mut returning, GbButton::Up, STEP);
        assert_eq!(returning.map.name(), "FourIsland_LoreleisHouse");
        let mut daycare = game_on("FourIsland", 12, 14);
        daycare.vars.set("VAR_MAP_SCENE_FOUR_ISLAND", 1);
        press(&mut daycare, GbButton::Up);
        assert_eq!(daycare.map.name(), "FourIsland_PokemonDayCare");
        let mut five = game_on("FiveIsland_Harbor", 8, 3);
        step(&mut five, GbButton::Up, STEP);
        assert_eq!(five.map.name(), "FiveIsland");
    }

    /// Enter from the original harbor warp, watch the complete rival scene,
    /// and physically leave/re-enter the same harbor. A finished scene must
    /// keep its hide flag instead of recreating the rival on every visit.
    #[test]
    fn four_island_native_rival_first_arrival_and_return_visit() {
        let mut g = game_on("FourIsland_Harbor", 8, 3);
        g.set_flag("FLAG_SYS_GAME_CLEAR");
        g.vars.set("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F", 5);
        g.bag.add("RAINBOW_PASS", 1);
        assert_eq!(g.vars.get("VAR_MAP_SCENE_FOUR_ISLAND"), 0);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "FourIsland");
        let said = field029_drive_until(&mut g, "Four Island original rival scene releases the player", |g|
            g.vars.get("VAR_MAP_SCENE_FOUR_ISLAND") == 1
                && g.script_run.is_none() && g.dialogue.is_none()
                && !g.script_lock && !g.script_lock_all && !g.has_active_movements());
        assert!(said.iter().any(|text| text.contains("POKéMON") && text.contains("EGG")), "{said:?}");
        assert!(said.iter().any(|text| text.contains("Be smelling ya!")), "{said:?}");
        assert!(g.has_flag("FLAG_HIDE_FOUR_ISLAND_RIVAL"));
        assert!(!on_field(&g).any(|npc|npc.local_id.as_deref() == Some("LOCALID_FOUR_ISLAND_RIVAL")));
        assert_eq!(g.actor.tile(), (9, 28), "original PlayerWatchRivalExit walk");
        assert_eq!(g.actor.facing(), Direction::Right);

        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.actor.tile(), (10, 28));
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "FourIsland_Harbor");
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "FourIsland");
        idle_frames(&mut g, 120);
        assert_eq!(g.vars.get("VAR_MAP_SCENE_FOUR_ISLAND"), 1);
        assert!(g.has_flag("FLAG_HIDE_FOUR_ISLAND_RIVAL"), "OnTransition may reveal him only before scene 1");
        assert!(!on_field(&g).any(|npc|npc.local_id.as_deref() == Some("LOCALID_FOUR_ISLAND_RIVAL")));
        assert!(g.script_run.is_none() && g.dialogue.is_none());
        assert!(!g.script_lock && !g.script_lock_all);
    }

    /// Hit animation: attacks set a shake state that decays over frames.
    #[test]
    fn battle_hit_animation_plays_and_decays() {
        let mut g = game_on("Route1", 10, 6);
        g.pending_encounter = Some(("PIDGEY".to_string(), 2));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        if let Some(b) = g.battle.as_mut() {
            // A foe that survives the strike: the hit feedback lands with the
            // damage — after the move's own animation (M583) — so the battle
            // has to still be running when it does.  A one-hit KO ends the
            // battle first and the deferred shake never gets to play.
            b.enemy.hp = 200;
            b.enemy.max_hp = 200;
        }
        choose_move(&mut g, 0);
        // Resolving begins: turn handoff + native AttackPrefix + SCRATCH anim
        // run before the strike arms the enemy hit shake.
        let mut seen_anim = false;
        for _ in 0..240 {
            mash_frame(&mut g, GbButton::A);
            if let Some(b) = g.battle.as_ref() {
                if b.hit_anim.is_some() {
                    seen_anim = true;
                    break;
                }
            }
            if g.battle.is_none() {
                break;
            }
        }
        assert!(seen_anim, "a hit animation must play during the strike");
        // Once over, the animation decays to None.
        if let Some(b) = g.battle.as_mut() {
            for _ in 0..12 {
                input.begin_frame();
                input.press(GbButton::A);
                b.update(&g.pokedex, &g.chart, &input);
                input.release(GbButton::A);
            }
            assert!(b.hit_anim.is_none(), "animation decays after a few frames");
            b.debug_weaken_enemies(1);
        }
    }

    /// M584: the waiting cursor (the red press-me arrow) holds off while a
    /// strike's own animation plays — the ROM's "X used MOVE!" box carries
    /// none (its frames belong to the battle script, like the send-out's),
    /// which is what the `battle_move_anim` frame showed.
    #[test]
    fn the_move_anim_holds_the_waiting_cursor_off() {
        let mut g = game_on("Route1", 10, 6);
        g.pending_encounter = Some(("PIDGEY".to_string(), 2));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        choose_move(&mut g, 0);
        let mut saw_anim = false;
        let mut saw_cursor = false;
        for _ in 0..200 {
            input.begin_frame();
            g.update(&input);
            let Some(b) = g.battle.as_ref() else { break };
            if b.move_anim.is_some() {
                assert!(
                    !b.debug_message_waits_for_a(),
                    "no press cursor while the move animation plays"
                );
                saw_anim = true;
            } else if b.debug_message_waits_for_a() {
                saw_cursor = true;
            }
        }
        assert!(saw_anim, "the strike's animation ran");
        assert!(saw_cursor, "and the cursor comes back for later messages");
    }

    /// M584: the move list is the ROM's two-column grid — LEFT/RIGHT step
    /// along it (`HandleMoveSelectInput`, battle_controller_player.c:1738) —
    /// which is how a second move is reachable at all (the GROWL oracle
    /// scene picks the list's second entry with a RIGHT).
    #[test]
    fn move_select_takes_left_and_right_along_the_grid() {
        let mut g = game_on("Route1", 10, 6);
        g.pending_encounter = Some(("PIDGEY".to_string(), 2));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        march_to_menu(&mut g);
        // FIGHT opens the list with the cursor on the first slot.
        tap_frame(&mut g, GbButton::A);
        let cursor = |g: &FireRedGame| g.battle.as_ref().map(|b| b.debug_move_cursor());
        assert_eq!(cursor(&g), Some(0), "FIGHT opens the move list");
        // The starter knows two moves: RIGHT steps onto the second.
        tap_frame(&mut g, GbButton::Right);
        assert_eq!(cursor(&g), Some(1), "RIGHT steps along the row");
        tap_frame(&mut g, GbButton::Left);
        assert_eq!(cursor(&g), Some(0), "and LEFT comes back");
    }

    /// M583: a strike's damage reaches the *healthboxes* when its animation
    /// ends — the port applies the damage up front, so the boxes hold the
    /// pre-strike value while the move plays (that is what the ROM frame
    /// shows), and the hit jitter rides the same beat.
    #[test]
    fn strike_damage_and_jitter_wait_for_the_animation() {
        let mut g = game_on("Route1", 10, 6);
        g.pending_encounter = Some(("PIDGEY".to_string(), 2));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        let before = g.battle.as_ref().unwrap().enemy.hp;
        choose_move(&mut g, 0);
        let mut animated=0;let mut jitter_seen=false;let mut bar_seen=false;let mut committed=false;
        for _ in 0..600 {
            input.begin_frame();g.update(&input);
            let Some(b)=g.battle.as_ref() else {break;};
            if b.debug_pending_single_damage().is_some_and(|p|p["player_attacks"]==true) {
                assert_eq!(b.enemy.hp,before,"actual HP is unchanged while controllers execute");
                if b.move_anim.as_ref().is_some_and(|a|!a.enemy_is_attacker()) {
                    animated+=1;assert_eq!(b.hp_show[1],Some(before));assert!(b.hit_anim.is_none());assert!(b.hp_anim.is_none());
                }
                if b.hit_anim.is_some() {jitter_seen=true;assert!(b.hp_anim.is_none(),"waitstate precedes healthbarupdate");}
                if b.hp_anim.is_some_and(|(enemy,_,_)|enemy) {bar_seen=true;assert!(b.hit_anim.is_none());}
            } else if b.enemy.hp<before {committed=true;}
        }
        assert!(animated>5,"move animation observed before actual damage");
        assert!(jitter_seen && bar_seen && committed,"ordered hit/healthbar/datahp controllers observed");

    }

    /// Icefall Cave maze (Four Island) + Lorelei's house talk.
    #[test]
    fn icefall_cave_and_lorelei_house() {
        // Four Island (38,12) -> cave entrance.
        let mut g = game_on("FourIsland", 38, 13);
        // The maze visit starts after the rival has left the harbor.
        g.vars.set("VAR_MAP_SCENE_FOUR_ISLAND", 1);
        g.set_flag("FLAG_HIDE_FOUR_ISLAND_RIVAL");
        step(&mut g, GbButton::Up, STEP); // walkable cave door
        assert_eq!(g.map.name(), "FourIsland_IcefallCave_Entrance");
        // Entrance (10,21) -> 1F.
        g.teleport(10, 22);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "FourIsland_IcefallCave_1F");
        // 1F (12,12) -> B1F and back.
        g.teleport(12, 13);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "FourIsland_IcefallCave_B1F");
        g.teleport(12, 11);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "FourIsland_IcefallCave_1F");
        // 1F (3,6) -> the Back chamber.
        g.teleport(3, 7);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "FourIsland_IcefallCave_Back");
        // Lorelei's house: talk (story text, no battle). She is at home only
        // once the Back chamber's scene has played (M568) — the walk above is
        // that beat, and this is a fresh game, so it repeats the clear.
        let mut g2 = game_on("FourIsland_LoreleisHouse", 7, 5);
        g2.clear_flag("FLAG_HIDE_LORELEI_IN_HER_HOUSE");
        g2.enter_map("FourIsland_LoreleisHouse", 7, 5);
        press(&mut g2, GbButton::Up);
        press(&mut g2, GbButton::A);
        let _text=field082_read_text(&mut g2,"Lorelei actual field message");
        assert!(field082_message_open(&g2), "Lorelei talks about the island");
    }

    /// The champion's room scene, played to the fight: the room's own
    /// `..._OnFrame` walks the player in from the warp tile (`Movement_
    /// PlayerEnter`'s ten `walk_up`s), pages the intro and lets
    /// `trainerbattle_no_intro` start the battle.  The label carries the room's
    /// whole scene, so the room is entered at its own warp tile (6,19) the way
    /// the ladder leaves the party there.
    fn champion_room_to_battle(g: &mut FireRedGame) {
        let intro = field029_drive_until(g, "champion room original entrance and intro", |g| g.battle.is_some());
        assert!(!intro.is_empty(), "the actual champion introduction must be printed before battle");
    }

    /// Champion wins write a Hall of Fame record that save/load keeps.
    #[test]
    fn champion_writes_hall_of_fame() {
        let mut g = game_on("PokemonLeague_ChampionsRoom", 6, 19);
        // The room's own scene (M1067): the walk-in, the intro box, then Blue —
        // with the team `VAR_STARTER_MON` picks (the test party's Charmander is
        // 0, so `..._BattleCharmander` is the *player's* Charmander and Blue
        // fields his Squirtle line).
        champion_room_to_battle(&mut g);
        let b = g.battle.as_ref().expect("champion battle");
        assert_eq!(b.trainer_id.as_deref(), Some("CHAMPION_FIRST_CHARMANDER"));
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 80;
            b.player.max_hp = 3000;
            b.player.hp = 3000;
            b.player.attack = 300;
            b.player.sp_atk = 300;
            b.player.speed = 300;
            // The champion's SAND_ATTACK lowers the player's accuracy stage
            // (now functional), so an A-mash loop can burn SCRATCH's PP and
            // get stuck in the move list. Generous PP keeps the loop simple.
            b.player.moves = vec![("SCRATCH".into(), 100), ("GROWL".into(), 100)];
            b.debug_weaken_enemies(1);
        }
        let mut input = InputState::new();
        // Both sides' strikes run their own chains now (M867), so a turn costs
        // the animation rather than the message beat.
        for _ in 0..48000 {
            mash_frame(&mut g, GbButton::A);
            if g.battle.is_none() {
                drain_evolutions(&mut g);
                break;
            }
        }
        assert!(g.battle.is_none(), "champion battle must finish");
        // The win's own scene runs on: `setflag FLAG_DEFEATED_CHAMP`
        // (`scripts.inc:66`) is its very next beat.
        for _ in 0..600 {
            if g.has_flag("FLAG_DEFEATED_CHAMP") {
                break;
            }
            idle_frames(&mut g, 1);
        }
        assert!(g.has_flag("FLAG_DEFEATED_CHAMP"), "the champion's defeat flag");
        // …then OAK's walk-in and the `warp` into the Hall of Fame, whose own
        // OnFrame writes the record — and, first, clears the League's flags
        // again (`EventScript_SetDefeatedEliteFourFlagsVars` →
        // `EventScript_ResetEliteFour`): the ladder is ready for a rematch the
        // moment the player is inducted, exactly as the ROM leaves it.
        for _ in 0..40000 {
            if !g.hall_of_fame.is_empty() {
                break;
            }
            field029_text_step(&mut g);
        }
        assert_eq!(g.hall_of_fame.len(), 1, "record written");
        assert!(
            !g.has_flag("FLAG_DEFEATED_CHAMP"),
            "the Hall of Fame's own `ResetEliteFour` puts the ladder back"
        );
        let rec = &g.hall_of_fame[0];
        assert!(!rec.is_empty());
        // The starter evolves at 16 (Charmander's EVO_LEVEL) and the league run
        // levels it past that, so the record holds CHARMELEON — but only when
        // the mon survived the champion: `grant_exp_from_foes` splits exp
        // among the party members still standing (Gen III participants), and a
        // mutual KO leaves a Won battle with nobody to level.
        assert!(rec[0].0 == "CHARMANDER" || rec[0].0 == "CHARMELEON");
        assert!(rec[0].1 >= 5);
        // Persisted.
        let save = g.to_save();
        assert_eq!(save.hall_of_fame.len(), 1);
        let mut g2 = FireRedGame::new("PokemonLeague_ChampionsRoom").unwrap();
        g2.load_save(&save);
        assert_eq!(g2.hall_of_fame.len(), 1);
    }

    /// A game with the champion beaten. Decline replacement moves through
    /// the actual learning prompt so the fixture retains its attack.
    fn champion_beaten() -> FireRedGame {
        let mut g = game_on("PokemonLeague_ChampionsRoom", 6, 19);
        champion_room_to_battle(&mut g);
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 80;
            b.player.max_hp = 3000;
            b.player.hp = 3000;
            b.player.attack = 300;
            b.player.sp_atk = 300;
            b.player.speed = 300;
            b.player.moves = vec![("SCRATCH".into(), 100), ("GROWL".into(), 100)];
            b.debug_weaken_enemies(1);
        }
        let mut input = InputState::new();
        // The champion carries a full team at 1 HP each (`debug_weaken_enemies`)
        // and CHARMANDER's own level-ups page on A, so the budget is a whole
        // fight's — and every turn now runs both strikes' chains to their end
        // (M867's `waitanimation` and the bar), not the message clock's beat.
        for _ in 0..48000 {
            story_battle_step(&mut g);
            if g.battle.is_none() {
                drain_evolutions(&mut g);
                break;
            }
        }
        assert!(g.battle.is_none(), "champion battle did not return: {}", g.debug_state());
        assert!(g.defeated_trainers.iter().any(|t| t == "CHAMPION_FIRST_CHARMANDER"));
        // The win's own scenes run on (M1067): OAK's walk-in, the warp into the
        // Hall of Fame, the record effect and `special EnterHallOfFame`, which
        // is what puts the player on the League door with the ending scene
        // queued.  Drive them to that state — the one this helper has always
        // handed back.
        for _ in 0..60000 {
            if g.map.name() == "IndigoPlateau_Exterior" && g.vars.get("VAR_MAP_SCENE_INDIGO_PLATEAU_EXTERIOR") == 1 {
                break;
            }
            if g.hall_of_fame_screen.is_some() {
                mash_frame(&mut g, GbButton::A);
            } else {
                field029_text_step(&mut g);
            }
        }
        assert_eq!(g.map.name(), "IndigoPlateau_Exterior", "induction returns through the real credits warp: {}", g.debug_state());
        assert!(g.cutscene.is_none(), "original map callback replaces the hand-written scene");
        assert_eq!(g.vars.get("VAR_MAP_SCENE_INDIGO_PLATEAU_EXTERIOR"), 1);
        assert!(g.menu.is_none() && g.dialogue.is_none(), "no UI owner is cleared by the fixture");
        g
    }

    /// The existing closing-page pixel oracle is independent of Game. This
    /// boundary test checks the callback/reset ownership around that tail.
    #[test]
    fn credits_done_page_renders_the_end_art() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("PalletTown", 6, 8);
        let map = crate::credits_roll_map::CreditsMapScene::new(g.map.clone(), 0, 0);
        g.credits = Some(Box::new(CreditsScreen::closing_entry_for_test(false, map)));
        for _ in 0..1500 {
            if g.credits.as_deref().is_some_and(CreditsScreen::at_the_end) { break; }
            idle_frames(&mut g, 1);
        }
        assert!(g.credits.as_deref().is_some_and(CreditsScreen::at_the_end));
        let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
        g.draw(&mut fb);
        assert!(fb.data.chunks_exact(4).filter(|p| p[..3] != [0,0,0]).count() > 100);
        let mut input = InputState::new();
        input.press(GbButton::A);
        g.update(&input);
        assert!(g.credits.is_some(), "A changes WAITBUTTON to TERMINATE");
        idle_frames(&mut g, 1);
        assert!(g.credits.is_none() && g.soft_reset_requested);
    }

    /// M339: the dex detail renders the species front sprite at the
    /// top-right (half-scale 32×32) for the full dex — PIKACHU sample.
    #[test]
    fn dex_detail_renders_front_sprite() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("Route1", 12, 6);
        g.set_flag("FLAG_SYS_POKEDEX_GET");
        g.dex_catch("PIKACHU");
        g.battle = None;
        dex_ui_open(&mut g);
        // The dex opens on its table of contents with the ▶ already on
        // NUMERICAL MODE (the list's first *item* — row 0 is a heading, M659):
        // A opens the list, A again the entry.
        dex_ui_key(&mut g, GbButton::A, "Numerical", 6);
        // The list is the Kanto dex in numerical order (M667), so the ▶
        // walks to PIKACHU's row (national #25) before A opens its page.
        for _ in 0..24 {
            dex_ui_key(&mut g, GbButton::Down, "Numerical", 6);
        }
        dex_ui_key(&mut g, GbButton::A, "Mon", 5);
        assert_eq!(dex_ui_state(&g)["species"], 25);
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        // The front sprite occupies (196,6)..(228,70) — count colored px.
        let mut colored = 0u32;
        for y in 6..70 {
            for x in 196..228 {
                let i = (y * SCREEN_W + x) as usize * 4;
                let px = &fb.data[i..i + 4];
                if px != [0, 0, 0, 255] && px != [0xF8, 0xF8, 0xF8, 255] {
                    colored += 1;
                }
            }
        }
        assert!(colored > 100, "front sprite drawn ({colored} px)");
    }

    #[test]
    fn credits_owns_callback_without_advancing_old_field_objects_or_tilesets() {
        let mut g = game_on("PalletTown", 6, 8);
        let before_objects = g.debug_state()["npcs"].clone();
        let before_tiles = g.tileset_anim_counters.clone();
        let before_actor = (g.actor.px(), g.actor.py());
        let before_clock = g.play_frames;
        g.start_credits_roll();
        for _ in 0..100 {
            press(&mut g, GbButton::A);
        }
        assert_eq!(g.debug_state()["npcs"], before_objects);
        assert_eq!(g.tileset_anim_counters, before_tiles);
        assert_eq!((g.actor.px(), g.actor.py()), before_actor);
        assert!(g.play_frames > before_clock, "main-loop clock remains independent");
        assert_eq!(g.credits.as_ref().unwrap().page(), 0, "A cannot skip STAFF's own hold");
        assert!(!g.soft_reset_requested);
    }

    #[test]
    fn authored_credits_scene_sprites_use_selected_art() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g=game_on("PalletTown",6,8);
        g.authored_credits = Some(Box::new(AuthoredCreditsScreen {
            timeline: None,
            female: false,
            page: 0,
            frame: 0,
            scroll: 0,
        }));
        let mut fb =
            FrameBuffer::new(RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32), Rgba::rgb(0, 0, 0));
        g.draw(&mut fb);
        // Charizard page: the sprite region (88,24)..(128,64) carries the
        // charizard art — count non-ground pixels via palette sanity (any
        // pixel with a red-dominant channel, charizard is orange).
        let mut red = 0u32;
        for y in 24..64 {
            for x in 88..128 {
                let i = (y * SCREEN_W + x) as usize * 4;
                if fb.data[i] > fb.data[i + 2] && fb.data[i] > 64 {
                    red += 1;
                }
            }
        }
        assert!(red > 20, "charizard scene sprite drawn ({red} px)");
        // Page 4 (venusaur group) uses a different scene: the sprite
        // region palette shifts to green-dominant.
        let mut g2 = game_on("PalletTown", 6, 8);
        g2.authored_credits = Some(Box::new(AuthoredCreditsScreen {
            timeline: None,
            female: false,
            page: 4,
            frame: 0,
            scroll: 0,
        }));
        let mut fb2 = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g2.draw(&mut fb2);
        let mut green = 0u32;
        for y in 24..64 {
            for x in 88..128 {
                let i = (y * SCREEN_W + x) as usize * 4;
                if fb2.data[i + 1] > fb2.data[i] && fb2.data[i + 1] > 64 {
                    green += 1;
                }
            }
        }
        assert!(green > 20, "venusaur scene sprite drawn ({green} px)");
        // Walking-sheet scenes (player_male at page 16): the sheet frame
        // renders at the sprite region.
        let mut g3 = game_on("PalletTown", 6, 8);
        g3.authored_credits = Some(Box::new(AuthoredCreditsScreen {
            timeline: None,
            female: false,
            page: 16,
            frame: 0,
            scroll: 0,
        }));
        let mut fb3 = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g3.draw(&mut fb3);
        let mut colored3 = 0u32;
        for y in 24..88 {
            for x in 88..152 {
                let i = (y * SCREEN_W + x) as usize * 4;
                if fb3.data[i..i + 3] != [0, 0, 0] {
                    colored3 += 1;
                }
            }
        }
        assert!(colored3 > 100, "player walk scene drawn ({colored3} px)");
        // The pokeball page (page 28 group) renders the pokeball art.
        let mut g4 = game_on("PalletTown", 6, 8);
        g4.authored_credits = Some(Box::new(AuthoredCreditsScreen {
            timeline: None,
            female: false,
            page: 28,
            frame: 0,
            scroll: 0,
        }));
        let mut fb4 = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g4.draw(&mut fb4);
        let mut red_ball = 0u32;
        for y in 24..88 {
            for x in 88..152 {
                let i = (y * SCREEN_W + x) as usize * 4;
                if fb4.data[i] > 100 && fb4.data[i + 1] < 100 {
                    red_ball += 1;
                }
            }
        }
        assert!(red_ball > 100, "pokeball scene drawn ({red_ball} px)");
    }

    #[test]
    fn credits_ground_animation_stays_under_the_character() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut screen=AuthoredCreditsScreen {timeline:None,female:false,page:16,frame:0,scroll:0};
        let mut a=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);
        let mut b=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);
        screen.draw(&mut a);screen.scroll=8;screen.draw(&mut b);
        let mut changed=0;
        for y in 88..90 {for x in 88..152 {let i=(y*240+x)*4;if a.data[i..i+4]!=b.data[i..i+4]{changed+=1;}}}
        assert!(changed>0,"ground advances to its next 64x32 frame below the character");
        for y in 0..160 {for x in 0..8 {let i=(y*240+x)*4;assert_eq!(&b.data[i..i+4],&[0,0,0,255],"no ground sheet repeated over the screen");}}
    }

    #[test]
    fn champion_rolls_credits() {
        // The champion, induction and League-door scene must hand over to
        // the complete credits callback, then reset without rewriting save.
        let mut g = champion_beaten();
        let mut frames = 0;
        while (g.cutscene.is_some() || g.credits.is_none()) && frames < 4000 {
            idle_frames(&mut g, 1);
            frames += 1;
        }
        assert!(g.credits.is_some(), "credits handoff: {}", g.debug_state());
        let mut maps = std::collections::BTreeSet::new();
        let mut mons = std::collections::BTreeSet::new();
        let mut saw_staff = false;
        for _ in 0..18000 {
            let Some(credits) = g.credits.as_ref() else { break; };
            if credits.at_the_end() { break; }
            let state = credits.debug_state();
            saw_staff |= state["committed_text"] == "TitleStaff";
            if let Some(which) = state["map"]["which"].as_u64() { maps.insert(which); }
            if state["mainseqno"] == 13 { mons.insert(state["which"].as_u64().unwrap()); }
            idle_frames(&mut g, 1);
        }
        assert!(saw_staff);
        assert_eq!(maps.into_iter().collect::<Vec<_>>(), (0..13).collect::<Vec<_>>());
        assert_eq!(mons.into_iter().collect::<Vec<_>>(), (0..4).collect::<Vec<_>>());
        assert!(g.credits.as_deref().is_some_and(CreditsScreen::at_the_end), "original THE END waits for input");
        let saves = g.hof_test_saves.len();
        field029_tap(&mut g, GbButton::A);
        idle_frames(&mut g, 1);
        assert!(g.credits.is_none() && g.soft_reset_requested);
        assert_eq!(g.hof_test_saves.len(), saves, "credits exit does not save again");
        assert_eq!(g.hall_of_fame.len(), 1);
    }

    /// Oak's-lab rival: after the starter is chosen he challenges with the
    /// counter starter; winning flags the event and removes him (also lets
    /// Mom start healing the party afterwards).
    #[test]
    fn lab_rival_challenges_after_starter() {
        let mut g = fresh_game("PalletTown_ProfessorOaksLab", 8, 5);
        g.player_name = "RED".into();
        g.rival_name = "BLUE".into();
        g.story_flags.push("oak_intro_seen".into());
        g.story_flags.push("pika_intro_seen".into());
        // Choose BULBASAUR via the ball at (8,4); the rival walks to *his*
        // ball, takes it and leaves the map var at 3 (`…_RivalPicksStarter` →
        // `…_RivalTakesStarter`), which is what arms the south row. Walking
        // onto row 8 then runs `…_RivalBattleTriggerMid` — "Wait! Let's check
        // out our POKéMON!" and the two approaches, then
        // `trainerbattle_earlyrival`.
        start_the_lab_rival_battle(&mut g);
        let b = g.battle.as_ref().expect("rival battle starts");
        assert_eq!(b.trainer_id.as_deref(), Some("RIVAL_OAKS_LAB_CHARMANDER"));
        assert_eq!(b.enemy.species, "CHARMANDER", "counter starter");
        assert!(b.has_first_battle_tutorial());
        // Admission still belongs to the field transition. InitBattle owns
        // the reset only after that transition hands over its callback.
        for _ in 0..2000 {
            if !g.trainer_party_ot_pending { break; }
            g.update(&InputState::new());
        }
        assert!(!g.trainer_party_ot_pending);
        assert!(!g.native_field_tasks.pool.slots.iter().any(|task|
            task.active && task.function == crate::field_tasks::Function::ScriptMovement),
            "CB2_InitBattleInternal retires the rival's field movement task");
        // Win quickly.
        if let Some(b) = g.battle.as_mut() {
            b.enemy.hp = 1;
            b.player.level = 12;
            b.player.max_hp = 40;
            b.player.hp = 40;
            b.player.attack = 60;
            b.player.speed = 80;
            b.player.moves = vec![("TACKLE".to_string(), 35)];
            b.debug_weaken_enemies(1);
        }
        // The win hands the frame back to `…_EndRivalBattle` (the macro's own
        // `CB2_ReturnToFieldContinueScriptPlayMapMusic`): the heal, the "Smell
        // you later!" box, the rival's walk out and the `setvar …, 4`.
        page_scene_until(&mut g, |g| {
            g.battle.is_none() && g.script_run.is_none() && g.dialogue.is_none()
        });
        assert!(g.battle.is_none(), "battle finished");
        assert!(g.script_run.is_none(), "the ending scene ran out");
        assert!(
            g.story_flags.iter().any(|f| f == "beat_rival_in_oaks_lab"),
            "flag set"
        );
        assert_eq!(
            g.vars.get("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB"),
            4,
            "the map var carries the same state"
        );
        assert!(
            !on_field(&g).any(|n| n.script == "PalletTown_ProfessorOaksLab_EventScript_Rival"),
            "rival gone after the win"
        );
    }

    /// The original parcel scene unlocks the Pokédex menu and grants five
    /// balls. Beating the lab rival alone does not grant a Pokédex.
    #[test]
    fn pokedex_granted_after_rival() {
        let mut g = game_on("PalletTown_ProfessorOaksLab", 5, 5);
        // game_on's general post-starter bag includes five fixture balls;
        // this pre-Pokédex case starts before that original one-time reward.
        g.bag = firered_data::Bag::default();
        assert_eq!(g.bag.count("POKE_BALL"), 0);
        g.player_name = "RED".into();
        g.story_flags.push("oak_intro_seen".into());
        g.story_flags.push("pika_intro_seen".into());
        // The native pre-grant menu has no POKEDEX row.
        press(&mut g, GbButton::Start);
        pump_menu(&mut g);
        assert!(!g.menu.as_ref().unwrap().root_items().contains(&"POKéDEX"));
        press(&mut g, GbButton::Start); // close
        // Pre-flag the rival win and the parcel errand, then talk to Oak: his
        // own script runs `…_ReceiveDexScene` (M718) — `goto_if_ge
        // VAR_MAP_SCENE_VIRIDIAN_CITY_MART, 1` — so page it like a player.
        g.story_flags.push("beat_rival_in_oaks_lab".into());
        g.bag.add("OAKS_PARCEL", 1);
        g.vars.set("VAR_MAP_SCENE_VIRIDIAN_CITY_MART", 1);
        g.teleport(6, 4);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        let texts = drive_scene_pressing(&mut g, 6000);
        assert!(g.script_run.is_none() && !g.script_lock,
            "dex scene must release the field: {}", field082_diagnostic(&g));
        assert_eq!(g.bag.count("POKE_BALL"), 5);
        assert_eq!(g.bag.count("OAKS_PARCEL"), 0);
        assert!(g.has_flag("FLAG_SYS_POKEDEX_GET"));
        let joined = texts.join(" | ");
        assert!(
            g.vars.get("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB") >= 6,
            "the dex scene ran: {joined}"
        );
        assert!(joined.contains("POKéDEX"), "{joined}");
        // Now the menu opens the dex page after the actual release.
        g.dex_see("CHARMANDER"); // the starter is a real seen species, unlike an empty sanity-rejected Dex
        dex_ui_open(&mut g);
        assert_eq!(dex_ui_state(&g)["main"], "Top", "dex opens after grant");
    }

    /// Bicycle chain: fan-club chairman asks about his POKéMON, tells the
    /// story, gives the voucher; the Cerulean clerk exchanges it for the
    /// ROM's own `ITEM_BICYCLE`; the bag's USE mounts it (MOVE_SPEED_FAST_2
    /// steps, `BikeTransition_MoveDirection`, src/bike.c:194).
    #[test]
    fn bike_voucher_to_the_bicycle() {
        let mut g = game_on("VermilionCity_PokemonFanClub", 4, 4);
        field029_tap(&mut g, GbButton::Right); // chairman at (5,4)
        field029_tap(&mut g, GbButton::A);
        until_choice(&mut g);
        field029_tap(&mut g, GbButton::A); // YES — the story, and the voucher with it
        let said=field029_scene_done(&mut g,"chairman original story and voucher receipt");
        assert!(said.iter().any(|t|t.contains("BIKE VOUCHER")),"original receipt text: {said:?}");
        assert_eq!(g.bag.count("BIKE_VOUCHER"), 1, "voucher given");
        // Start a real visit before saving; a saved viewport belongs to
        // its map/position and cannot be moved by editing just those fields.
        g.enter_map("CeruleanCity_BikeShop", 9, 5);
        let s = g.to_save();
        let mut g = FireRedGame::new("CeruleanCity_BikeShop").unwrap();
        g.load_save(&s);
        assert_eq!(g.bag.count("BIKE_VOUCHER"), 1, "voucher carried over");
        field029_tap(&mut g, GbButton::Up);
        field029_tap(&mut g, GbButton::A);
        let money = g.money;
        // His own script: the "Oh! A BIKE VOUCHER!" line, then the exchange
        // (`msgreceiveditem` + `setflag FLAG_GOT_BICYCLE` + `additem` +
        // `removeitem`), then "Thank you, come again!".
        field029_scene_done(&mut g,"clerk original voucher exchange and receipt");
        assert!(g.got_bike, "bike received");
        assert_eq!(g.bag.count("BIKE_VOUCHER"), 0, "voucher spent");
        assert_eq!(g.bag.count("BICYCLE"), 1, "the ROM's own ITEM_BICYCLE");
        assert!(g.story_flags.iter().any(|f| f == "got_bicycle"));
        assert_eq!(g.money, money, "voucher exchange has no price debit");
        field029_tap(&mut g,GbButton::A);
        field082_finish(&mut g,"clerk repeated visit after the exchange");
        assert_eq!(g.bag.count("BICYCLE"),1,"repeat talk does not grant another bicycle");
        assert_eq!(g.bag.count("BIKE_VOUCHER"),0);
        assert_eq!(g.money,money,"voucher exchange and repeated talk have no price debit");
        g.enter_map("PalletTown", 4, 8);
        let s2 = g.to_save();
        let mut g = FireRedGame::new("PalletTown").unwrap();
        g.load_save(&s2);
        assert!(g.got_bike, "bike persisted");
        // Riding starts from the bag's USE (`FieldUseFunc_Bike`): there is no
        // field shortcut (M767 — the port used to toggle it on B).
        let idx = g.bag.slots.iter().position(|(n, _)| n == "BICYCLE").unwrap();
        assert!(g.use_bag_item_on(idx, 0).is_empty(), "mounting prints nothing");
        assert!(g.bike_riding, "mounted");
        let mut inp = InputState::new();
        inp.begin_frame();
        inp.press(GbButton::Right);
        for _ in 0..12 {
            inp.begin_frame();
            g.update(&inp);
        }
        // The bike rides at MOVE_SPEED_FAST_2 — `BikeTransition_MoveDirection`
        // → `PlayerRideWaterCurrent`, 16 px in 6 frames (`src/bike.c:194`) —
        // so the 12 frames carry exactly two tiles.
        assert_eq!(g.actor.tile().0, 6, "bike 2 tiles / 12 frames at 6 a tile");
        // Continue rebuilds the saved bike avatar; a subsequent ordinary map
        // entry still applies that map's avatar transition.
        let save = g.to_save();
        let mut g2 = FireRedGame::new("Route1").unwrap();
        g2.load_save(&save);
        assert!(g2.got_bike);
        assert!(g2.bike_riding, "Continue restores the saved bike avatar");
        g2.enter_map("Route1",12,6);
        assert!(!g2.bike_riding, "parked after an ordinary map entry");
    }

    /// Without the voucher the clerk runs his own script
    /// (`CeruleanCity_BikeShop/scripts.inc:8-25`): `showmoneybox 0, 0`, the
    /// welcome line, then `multichoice MULTICHOICE_BIKE_SHOP`. The bike row is
    /// the ¥1,000,000 one — the price is never actually checked, so it always
    /// answers with "Sorry, you can't afford it!" — and both rows end in
    /// `ThankYouComeAgain` + `hidemoneybox`.
    #[test]
    fn the_bike_shop_shows_its_million_yen_row() {
        let mut g = game_on("CeruleanCity_BikeShop", 9, 4);
        field029_tap(&mut g, GbButton::Up); // clerk at (9,3)
        field029_tap(&mut g, GbButton::A);
        // `message` + `waitmessage` (asm/macros/event.inc's `msgbox` is the
        // same pair): the wait is `IsFieldMessageBoxHidden`, which the box's
        // own task flips once the *printer* is done — so a two-page greeting
        // is paged through with A before the list comes up.
        field029_multichoice(&mut g, "bike shop original priced list initialized");
        assert_eq!(g.money_box, Some((0, 0)), "`showmoneybox 0, 0`");
        let menu = g.multichoice.as_ref().expect("his list is up");
        assert_eq!(menu.rows(), ["BICYCLE", "NO THANKS"]);
        assert!(
            menu.row_tails()[0].contains("1,000,000"),
            "the price rides the {{CLEAR_TO}} column: {:?}",
            menu.row_tails()
        );
        field029_tap(&mut g, GbButton::A); // the bicycle row
        let all = field029_scene_done(&mut g, "bike purchase refusal and goodbye").join(" | ");
        assert!(all.contains("can't afford"), "{all}");
        assert!(all.contains("Come back again"), "{all}");
        assert_eq!(g.bag.count("BICYCLE"), 0, "the price is never taken");
        assert!(g.money_box.is_none(), "`hidemoneybox`");
    }

    /// Fan-club chairman (`VermilionCity_PokemonFanClub/scripts.inc:7-35`):
    /// the BIKE VOUCHER rides out of his story, and the story only comes out
    /// of a YES. A NO is `…_Text_ComeBackToHearStory`; once the voucher is
    /// gone he only says `…_Text_DidntComeToSeeAboutMonsAgain`.
    #[test]
    fn fan_club_chairman_asks_then_hands_over_the_voucher() {
        let mut g = game_on("VermilionCity_PokemonFanClub", 4, 4);
        field029_tap(&mut g, GbButton::Right);
        press(&mut g, GbButton::A);
        until_choice(&mut g);
        let ask = field082_registered_text(&g).unwrap_or_default();
        assert!(ask.contains("hear about"), "his own ask comes first: {ask}");
        assert!(field082_choice_ready(&g), "the actual YES/NO accepts input");
        press(&mut g, GbButton::Down); // cursor to NO
        press(&mut g, GbButton::A);
        idle_frames(&mut g, 1);
        assert_eq!(g.bag.count("BIKE_VOUCHER"), 0, "a NO gives nothing");
        assert!(!g.story_flags.iter().any(|f| f == "got_bike_voucher"));
        let no = field082_registered_text(&g).unwrap_or_default();
        assert!(no.contains("Come back when you want"), "{no}");
        close_dialogue(&mut g);

        // Asking again and answering YES runs the story, voucher and all.
        press(&mut g, GbButton::A);
        until_choice(&mut g);
        press(&mut g, GbButton::A); // YES
        let all = field082_finish(&mut g, "chairman's story and voucher").join(" | ");
        assert_eq!(g.bag.count("BIKE_VOUCHER"), 1, "voucher given");
        assert!(g.story_flags.iter().any(|f| f == "got_bike_voucher"));
        assert!(all.contains("My favorite RAPIDASH"), "{all}");
        assert!(all.contains("BIKE SHOP in CERULEAN CITY"), "{all}");
        assert!(all.contains("I hope you like cycling!"), "{all}");

        // From then on he only remembers his mons ({PLAYER} and all).
        press(&mut g, GbButton::A);
        let line = field082_read_text(&mut g, "chairman's repeat explanation");
        assert!(line.contains("Did you come see me about my"), "{line}");
        assert!(line.contains("RED"), "the {{PLAYER}} token expands: {line}");
    }

    /// The club's WOMAN and FAT MAN brag until they hear each other
    /// (`scripts.inc:51-91`). Their "spoke last" markers are temp flags
    /// (SPOKE_TO_WOMAN_LAST = FLAG_TEMP_2, SPOKE_TO_FAT_MAN_LAST =
    /// FLAG_TEMP_3): talking to one makes the *other* barb, and the barb
    /// clears the marker, so each barb needs the other to have spoken since.
    #[test]
    fn fan_club_regulars_trade_barbs_once_each() {
        let mut g = game_on("VermilionCity_PokemonFanClub", 3, 5);
        press(&mut g, GbButton::Right); // the WOMAN at (4,5)
        press(&mut g, GbButton::A);
        let own = field082_registered_text(&g).unwrap();
        assert!(own.contains("I just adore my SEEL"), "{own}");
        field082_finish(&mut g, "fan club woman's brag and flag");
        assert!(g.has_flag("FLAG_TEMP_2"), "SPOKE_TO_WOMAN_LAST set");
        assert!(!g.has_flag("FLAG_TEMP_3"), "the fat man has not spoken");

        // The FAT MAN answers her brag with his own mon, and his answer
        // clears her marker (SPOKE_TO_WOMAN_LAST) without setting his.
        g.teleport(8, 5);
        press(&mut g, GbButton::Left); // the FAT MAN at (7,5)
        press(&mut g, GbButton::A);
        let barb = field082_registered_text(&g).unwrap();
        assert!(barb.contains("My PIKACHU is twice as cute"), "{barb}");
        field082_finish(&mut g, "fan club man's retort clears the woman's flag");
        assert!(!g.has_flag("FLAG_TEMP_2"), "SPOKE_TO_WOMAN_LAST cleared");
        assert!(!g.has_flag("FLAG_TEMP_3"), "the barb is not a brag");

        // A second pass at him, with her marker gone, is his own brag — and
        // that one sets SPOKE_TO_FAT_MAN_LAST.
        press(&mut g, GbButton::A);
        let brag = field082_registered_text(&g).unwrap();
        assert!(brag.contains("Won't you admire my PIKACHU's"), "{brag}");
        field082_finish(&mut g, "fan club man's own brag sets his flag");
        assert!(g.has_flag("FLAG_TEMP_3"), "SPOKE_TO_FAT_MAN_LAST set");

        // …so she answers him in kind, clearing his marker.
        g.teleport(3, 5);
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::A);
        let answer = field082_registered_text(&g).unwrap();
        assert!(answer.contains("My SEEL is far more attractive"), "{answer}");
        field082_finish(&mut g, "fan club woman's retort clears the man's flag");
        assert!(!g.has_flag("FLAG_TEMP_3"), "SPOKE_TO_FAT_MAN_LAST cleared");

        // A map load wipes the temp block (`ClearTempFieldEventData`), so
        // both are back to bragging about their own mon.
        g.enter_map("VermilionCity_PokemonFanClub", 3, 5);
        assert!(!g.has_flag("FLAG_TEMP_2"), "temp flags do not survive a load");
        assert!(!g.has_flag("FLAG_TEMP_3"));
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::A);
        let again = field082_registered_text(&g).unwrap();
        assert!(again.contains("I just adore my SEEL"), "{again}");
    }

    /// The club's PIKACHU and SEEL: their own scripts run
    /// `waitse` + `playmoncry SPECIES_X, CRY_MODE_NORMAL` + the line +
    /// `waitmoncry` (`scripts.inc:93-111`) — M776. The `waitse` waits out
    /// whatever SE the A press left (the walk into the mon's own bump), so the
    /// cry lands a few frames later.
    #[test]
    fn fan_club_mon_greet_with_a_cry() {
        fn wait_for_cry(g: &mut FireRedGame, name: &str) {
            for _ in 0..30 {
                if g.sfx.recent().iter().any(|e| e.name == name) {
                    return;
                }
                idle_frames(g, 1);
            }
            panic!("{name}'s cry never played");
        }

        let mut g = game_on("VermilionCity_PokemonFanClub", 8, 6);
        press(&mut g, GbButton::Left); // PIKACHU at (7,6)
        press(&mut g, GbButton::A);
        wait_for_cry(&mut g, "PIKACHU");
        let cry = g
            .sfx
            .recent()
            .iter()
            .rev()
            .find(|e| e.name == "PIKACHU")
            .cloned()
            .unwrap();
        assert_eq!(cry.cry_mode.as_deref(), Some("normal"));
        assert!(field082_registered_text(&g).unwrap().contains("PIKACHU: Chu! Pikachu!"));
        // The script's own `waitmoncry` keeps the run busy a while — the next
        // talk needs it over.
        page_out(&mut g, 200);

        g.teleport(3, 6);
        press(&mut g, GbButton::Right); // SEEL at (4,6)
        press(&mut g, GbButton::A);
        wait_for_cry(&mut g, "SEEL");
        let cry = g
            .sfx
            .recent()
            .iter()
            .rev()
            .find(|e| e.name == "SEEL")
            .cloned()
            .unwrap();
        assert_eq!(cry.cry_mode.as_deref(), Some("normal"));
        assert!(field082_registered_text(&g).unwrap().contains("SEEL: Kyuoo!"));
    }

    /// The rooftop vending machines (`CeladonCity_DepartmentStore_Roof/
    /// scripts.inc:200-283`): three cans at ¥200/300/350, the money box and
    /// its list, `SE_VEND` on a buy, the "not enough money" line, the EXIT
    /// row's "Not thirsty!" — and each buy returns to the list.
    #[test]
    fn rooftop_vending_machine_sells_the_three_cans() {
        let mut g = game_on("CeladonCity_DepartmentStore_Roof", 10, 4);
        g.text_speed = 2;
        g.actor.set_facing(Direction::Up);
        field082_tap(&mut g, GbButton::A);
        page_vending(&mut g);
        for (row, item, label, price) in [
            (0, "FRESH_WATER", "FRESH WATER", 200),
            (1, "SODA_POP", "SODA POP", 300),
            (2, "LEMONADE", "LEMONADE", 350),
        ] {
            let money = g.money;
            let frame = g.sfx.frame();
            for _ in 0..row { field082_tap(&mut g, GbButton::Down); }
            field082_tap(&mut g, GbButton::A);
            field029_text(&mut g, "original vending receipt", &format!("A can of {label} popped out!"));
            assert_eq!(g.money, money - price, "removemoney precedes the receipt");
            assert_eq!(g.vars.get("VAR_TEMP_1"), row);
            assert!((frame..=g.sfx.frame()).any(|f|g.sfx.names_on(f).contains(&"SE_VEND")));
            idle_frames(&mut g, 600);
            assert_eq!(g.bag.count(item), 0, "additem waits for the receipt acknowledgement");
            page_vending(&mut g);
            assert_eq!(g.bag.count(item), 1);
            assert_eq!(g.money, money - price, "the next list must not charge again");
        }
        let money = g.money;
        for cancel in [false, true] {
            if cancel {
                field082_tap(&mut g, GbButton::A);
                page_vending(&mut g);
                field082_tap(&mut g, GbButton::B);
            } else {
                for _ in 0..3 { field082_tap(&mut g, GbButton::Down); }
                field082_tap(&mut g, GbButton::A);
            }
            let text = field082_finish(&mut g, "original vending exit").join(" ");
            assert!(text.contains("Not thirsty!"), "{text}");
            assert_eq!(g.vars.get("VAR_TEMP_1"), if cancel {127} else {3});
            assert_eq!(g.money_box, None);
            assert_eq!(g.money, money);
            assert!(!g.script_lock && g.script_run.is_none());
        }
    }

    /// The rooftop's thirsty girl (`CeladonCity_DepartmentStore_Roof/
    /// scripts.inc:3-190`): with no drink she only complains; with one she
    /// takes it and hands over that drink's TM — once per drink.
    #[test]
    fn thirsty_girl_trades_drinks_for_tms() {
        let mut g=game_on("CeladonCity_DepartmentStore_Roof",5,5);g.text_speed=2;g.actor.set_facing(Direction::Up);
        field082_tap(&mut g,GbButton::A);
        let empty=field082_read_text(&mut g,"original thirsty girl without drinks");
        assert!(empty.contains("I'm thirsty!"));assert_eq!(g.vars.get("VAR_TEMP_1"),0);
        field082_finish(&mut g,"original no-drink release");
        assert!(g.bag.add("FRESH_WATER",1));
        field082_tap(&mut g,GbButton::A);field082_wait_choice(&mut g,"offer Fresh Water");field082_tap(&mut g,GbButton::A);
        field029_multichoice(&mut g,"original one-drink list");assert_eq!(g.multichoice.as_ref().unwrap().rows(),["FRESH WATER","EXIT"]);
        field082_tap(&mut g,GbButton::A);field082_read_text(&mut g,"Fresh Water thank-you");
        idle_frames(&mut g,600);assert_eq!(g.bag.count("FRESH_WATER"),1);assert_eq!(g.bag.count("TM16"),0);
        field082_finish(&mut g,"original TM16 exchange");assert_eq!(g.bag.count("FRESH_WATER"),0);assert_eq!(g.bag.count("TM16"),1);assert!(g.has_flag("FLAG_GOT_TM16_FROM_THIRSTY_GIRL"));
        assert!(g.bag.add("FRESH_WATER",1));
        field082_tap(&mut g,GbButton::A);field082_wait_choice(&mut g,"repeat drink offer");field082_tap(&mut g,GbButton::A);field029_multichoice(&mut g,"repeat drink list");field082_tap(&mut g,GbButton::A);
        let repeat=field082_finish(&mut g,"original duplicate-drink refusal").join(" ");assert!(repeat.contains("I'm not thirsty after all!"),"{repeat}");assert_eq!(g.bag.count("FRESH_WATER"),1);assert_eq!(g.bag.count("TM16"),1);
        assert!(g.bag.add("SODA_POP",1));assert!(g.bag.add("LEMONADE",1));
        for (drink,tm,flag,row,rows) in [
            ("LEMONADE","TM33","FLAG_GOT_TM33_FROM_THIRSTY_GIRL",2,vec!["FRESH WATER","SODA POP","LEMONADE","EXIT"]),
            ("SODA_POP","TM20","FLAG_GOT_TM20_FROM_THIRSTY_GIRL",1,vec!["FRESH WATER","SODA POP","EXIT"]),
        ] {
            field082_tap(&mut g,GbButton::A);field082_wait_choice(&mut g,"remaining drink offer");field082_tap(&mut g,GbButton::A);field029_multichoice(&mut g,"original dynamic drink list");assert_eq!(g.multichoice.as_ref().unwrap().rows(),rows);
            for _ in 0..row {field082_tap(&mut g,GbButton::Down);}field082_tap(&mut g,GbButton::A);
            field082_finish(&mut g,"original drink and TM exchange");assert_eq!(g.bag.count(drink),0);assert_eq!(g.bag.count(tm),1);assert!(g.has_flag(flag));
        }
    }

    /// `checkplayergender` branches (`PokemonTower_1F/scripts.inc:21-33`,
    /// `SSAnne_1F_Room6/scripts.inc:15-28`): the port plays the male hero, so
    /// the "son" / "brother" lines are the ones it says.
    #[test]
    fn gender_branches_pick_the_male_lines() {
        // The Pokémon Tower lady: the asset carries the "girl" line, the row
        // gives the male one.
        let mut g = game_on("PokemonTower_1F", 7, 9);
        press(&mut g, GbButton::Up); // the lady at (7,8)
        press(&mut g, GbButton::A);
        let line = field082_read_text(&mut g,"original male Tower line").split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(line.contains("Bless your POKéMON-loving heart, son."), "{line}");
        close_dialogue(&mut g);

        // The S.S. ANNE room 6 lady: YES rests the party, NO gives her
        // gender-picked apology.
        let mut g = game_on("SSAnne_1F_Room6", 3, 6);
        g.party[0].hp = 1;
        press(&mut g, GbButton::Up); // the lady at (3,5)
        press(&mut g, GbButton::A);
        until_choice(&mut g);
        assert!(field082_choice_ready(&g));
        let no = field082_answer(&mut g,false,"original declined rest");
        assert_eq!(g.native_field_message.debug()["source"],"SSAnne_1F_Room6_Text_SorryYouLookLikeMyBrother");
        assert!(no.contains("You look like my little brother"), "{no}");
        assert_eq!(g.party[0].hp, 1, "a refusal heals nothing");
        close_dialogue(&mut g);

        // …and YES does put the party up.
        press(&mut g, GbButton::A);
        until_choice(&mut g);
        let yes = field082_answer(&mut g,true,"original rest farewell").split_whitespace().collect::<Vec<_>>().join(" ");
        assert_eq!(g.party[0].hp, g.party[0].max_hp, "the short rest heals");
        assert!(yes.contains("refreshed and chipper"), "{yes}");
    }

    /// M561 截图（手动跑）：`cargo test -p firered-app capture_m561_shots --
    /// --ignored`。两张图走的是游戏自己的 `draw`（与 debug 协议的
    /// `capture_frame` 同一条路径）：
    ///
    /// * `emote_bubble.png` —— 粉丝俱乐部欢迎场景里，BATTLE GIRL 头顶的
    ///   `Common_Movement_ExclamationMark` 气泡（第三帧，52 帧的那一段）；
    /// * `npc_step_frames.png` —— 同场景她走向玩家时的迈腿帧
    ///   （`NpcTakeStep` 的 Step 帧，脚本走位期间 `script_step` 置位）。
    #[test]
    #[ignore]
    fn capture_m561_shots() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs/regression-m561");
        let dir = dir.as_path();
        std::fs::create_dir_all(dir).unwrap();
        let mut g = game_on("SaffronCity_PokemonTrainerFanClub", 7, 14);
        g.fan_club_game_clear();
        g.enter_map("SaffronCity_PokemonTrainerFanClub", 7, 14);
        let girl = g
            .npcs
            .iter()
            .position(|n| n.script.contains("CrushGirl"))
            .expect("the battle girl");
        let shot = |g: &mut FireRedGame, name: &str| {
            let mut fb = FrameBuffer::new(
                dotzuki_engine::render_config::RenderConfig::new(
                    SCREEN_W as u32,
                    SCREEN_H as u32,
                ),
                Rgba::BLACK,
            );
            g.draw(&mut fb);
            fb.save_png(&dir.join(name)).unwrap();
        };
        // The bubble: it pops on `Common_Movement_ExclamationMark` and holds
        // its third frame for the 48-frame delay behind it.
        let mut waited = 0;
        while g.npc_emote.is_none() && waited < 400 {
            idle_frames(&mut g, 1);
            waited += 1;
        }
        assert!(g.npc_emote.is_some(), "the bubble went up");
        idle_frames(&mut g, 12);
        shot(&mut g, "emote_bubble.png");
        // The step frames: once the "Huh?" box is closed she walks over
        // (`…_Movement_FanApproachPlayer`), two legs alternating.
        until_dialogue(&mut g, 200);
        close_dialogue(&mut g);
        let mut waited = 0;
        while !g.npcs[girl].script_step && waited < 400 {
            idle_frames(&mut g, 1);
            waited += 1;
        }
        idle_frames(&mut g, 6);
        assert!(g.npcs[girl].script_step, "she is crossing a tile");
        shot(&mut g, "npc_step_frames.png");
    }

    /// The Saffron trainer fan club (`SaffronCity_PokemonTrainerFanClub/
    /// scripts.inc:96-330` + src/trainer_fan_club.c): before the Hall of Fame
    /// the four members on the map talk about trainers in general; entering
    /// the Hall of Fame hands over the first three fans and puts the other
    /// four members on the map, and the next visit plays the first-fans
    /// scene. After that each member answers by its own fan flag.
    #[test]
    fn fan_club_members_answer_by_their_own_fan_flag() {
        // A fresh save: the four late members are hidden (event_scripts.s:
        // 1033-1036) and the club's scene var is 0.
        let mut g = game_on("SaffronCity_PokemonTrainerFanClub", 7, 14);
        for flag in FireRedGame::FAN_CLUB_HIDE_FLAGS {
            let hidden = format!("hidden:{flag}");
            if !g.story_flags.iter().any(|f| *f == hidden) {
                g.story_flags.push(hidden);
            }
        }
        g.enter_map("SaffronCity_PokemonTrainerFanClub", 7, 14);
        assert!(
            !on_field(&g).any(|n| n.script.contains("BlackBelt") || n.script.contains("Beauty")),
            "the late four are off the map"
        );
        press(&mut g, GbButton::Up); // the BATTLE GIRL at (7,13)
        press(&mut g, GbButton::A);
        let before = field082_read_text(&mut g,"original fan club branch").split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            before.contains("TRAINERS are so cool when they're battling"),
            "{before}"
        );
        close_dialogue(&mut g);

        // The Hall of Fame runs Script_UpdateTrainerFanClubGameClear.
        g.fan_club_game_clear();
        assert_eq!(
            firered_data::fan_club::num_fans(g.fan_counter()),
            3,
            "members 1-3 are fans"
        );
        assert_eq!(g.fan_club_scene(), 1, "the club's scene var");
        g.enter_map("SaffronCity_PokemonTrainerFanClub", 7, 14);
        // OnTransition now sets the far-table poses before object spawn.
        // Those seats may be outside the live object viewport at the door;
        // clearing the four original flags enables their templates.
        for flag in FireRedGame::FAN_CLUB_HIDE_FLAGS {
            assert!(!g.has_flag(flag), "Hall of Fame enables {flag}");
        }
        assert!(g.npcs.iter().any(|n| n.script.contains("Beauty")));
        // The original OnFrame owns the turn, emote and first message.
        assert!(g.cutscene.is_none(), "no handwritten scene queue");
        assert!(g.pending_on_frame_map_script().is_some());
        until_dialogue(&mut g, 400);
        let first = field082_read_text(&mut g,"original fan club branch").split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(first.contains("Huh?"), "{first}");
        // A completed printer still leaves Std_MsgboxDefault's separate
        // waitbuttonpress. Answer that real wait, then observe the next
        // source registration instead of mistaking the old window for it.
        let speech = "SaffronCity_PokemonTrainerFanClub_Text_YourePlayerWereYourFansNow";
        for _ in 0..600 {
            let field = g.native_field_message.debug();
            if field["source"] == speech && !field["script_owner"].is_null() { break; }
            field082_text_step(&mut g);
        }
        assert_eq!(g.native_field_message.debug()["source"], speech);
        let meet = field082_read_text(&mut g,"original fan club branch").split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(meet.contains("we decided that we'll become"), "{meet}");
        assert!(meet.contains("RED"), "the {{PLAYER}} token expands: {meet}");
        field082_finish(&mut g, "original fan club meeting release");
        assert_eq!(g.fan_club_scene(), 2, "MeetFirstFans ends on 2");
        assert!(g.movements.is_empty(), "nothing left running");
        // The approach walk landed her next to the player (7,13) at (7,11).
        assert_eq!(
            g.npcs
                .iter()
                .find(|n| n.script.contains("CrushGirl"))
                .map(|n| n.tile()),
            Some((6, 15)),
            "two down, one left of her spawn (7,13)"
        );

        // A fan with company: the "always cheering" line. She walked over
        // during the welcome, so the player goes to her.
        g.teleport(6, 16);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        let fan = field082_read_text(&mut g,"original fan club branch").split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(fan.contains("I'll always be cheering for you!"), "{fan}");
        close_dialogue(&mut g);

        // A member who is *not* a fan, with three fans around (neither the
        // lone-hold-out case nor a fan): her own line, with the buffered name
        // (`Script_BufferFanClubTrainerName`: the rival here).
        // (Both sit at the far table: they are not the player's fans.)
        g.teleport(10, 4);
        press(&mut g, GbButton::Up); // the WOMAN at (10,3)
        press(&mut g, GbButton::A);
        let middle = field082_read_text(&mut g,"original fan club branch").split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(middle.contains("Recently, BLUE has been on fire."), "{middle}");
        close_dialogue(&mut g);

        // The Rocker buffers LT. SURGE instead of the rival.
        g.teleport(4, 7);
        press(&mut g, GbButton::Up); // the ROCKER at (4,6)
        press(&mut g, GbButton::A);
        let rocker = field082_read_text(&mut g,"original fan club branch").split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(rocker.contains("LT. SURGE's cool, huh?"), "{rocker}");
        close_dialogue(&mut g);

        // With exactly one fan left, that fan gets the only-fan line.
        let mut counter = 1 << (8 + 5);
        g.set_fan_counter(counter);
        assert_eq!(firered_data::fan_club::num_fans(g.fan_counter()), 1);
        g.teleport(10, 4);
        press(&mut g, GbButton::Up); // the WOMAN again
        press(&mut g, GbButton::A);
        let only = field082_read_text(&mut g,"original fan club branch").split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(only.contains("If it isn't RED!"), "{only}");
        assert!(only.contains("number-one-and-only fan"), "{only}");
        close_dialogue(&mut g);
    }

    /// The club's OnTransition runs `Script_TryLoseFansFromPlayTime`
    /// (`SaffronCity_PokemonTrainerFanClub/scripts.inc:83`): with five or more
    /// fans, every whole 12 play hours since the recorded hour costs one.
    #[test]
    fn fan_club_decays_over_play_time() {
        let mut g = game_on("SaffronCity_PokemonTrainerFanClub", 7, 14);
        // Only the post-meeting transition invokes the original decay special.
        g.vars.set("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB", 2);
        let mut counter = 0u16;
        for member in 0..firered_data::fan_club::NUM_MEMBERS {
            firered_data::fan_club::set_fan(&mut counter, member);
        }
        g.set_fan_counter(counter);
        g.vars.set(firered_data::fan_club::LOSE_FAN_TIMER_VAR, 0);
        assert_eq!(g.play_hours(), 0);
        // 25 play hours: two fans go, and the hour is stamped.
        g.play_frames = 25 * 60 * 3600;
        g.enter_map("SaffronCity_PokemonTrainerFanClub", 7, 14);
        assert_eq!(g.play_hours(), 25);
        assert_eq!(firered_data::fan_club::num_fans(g.fan_counter()), 6);
        assert_eq!(g.vars.get(firered_data::fan_club::LOSE_FAN_TIMER_VAR), 24);
        // Eleven hours later nothing moves…
        g.play_frames = 35 * 60 * 3600;
        g.enter_map("SaffronCity_PokemonTrainerFanClub", 7, 14);
        assert_eq!(firered_data::fan_club::num_fans(g.fan_counter()), 6);
        // …and twelve hours past the stamp costs exactly one more.
        g.play_frames = 36 * 60 * 3600;
        g.enter_map("SaffronCity_PokemonTrainerFanClub", 7, 14);
        assert_eq!(firered_data::fan_club::num_fans(g.fan_counter()), 5);
        assert_eq!(g.vars.get(firered_data::fan_club::LOSE_FAN_TIMER_VAR), 36);
    }

    /// 果粉商人（`CeruleanCity_House5_EventScript_BerryPowderMan`）现在跑他自己的
    /// 脚本（M726）：初见是一句 YES/NO 的开场，YES 之后要 BERRY POUCH 才借
    /// POWDER JAR（`goto_if_unset FLAG_SYS_GOT_BERRY_POUCH, …_NoBerries`），
    /// 之后每次来都是 `DisplayBerryPowderVendorMenu` 的果粉窗口 + 兑换表。
    /// 果粉只能从 Berry Crush（无线）里来，端口没有 —— 窗口显示 0。
    #[test]
    fn berry_powder_man_lends_his_jar_once() {
        let mut g = game_on("CeruleanCity_House5", 7, 5);
        field029_tap(&mut g, GbButton::Up); // the man at (7,4)
        field029_tap(&mut g, GbButton::A);
        field029_choice(&mut g, "powder man live YES/NO");
        assert!(field082_choice_ready(&g), "actual priority-80 question is ready");
        field029_tap(&mut g, GbButton::Down); // NO
        field029_tap(&mut g, GbButton::A);
        idle_frames(&mut g, 2);
        field029_scene_done(&mut g, "powder man native scene release");
        idle_frames(&mut g, 4);
        assert_eq!(g.bag.count("POWDER_JAR"), 0, "a NO gives nothing");

        // YES without the pouch: he calls the bluff (`…_NoBerries`).
        field029_tap(&mut g, GbButton::A);
        field029_choice(&mut g, "powder man live YES/NO");
        field029_tap(&mut g, GbButton::A); // YES
        field029_text(&mut g, "YES without pouch -> original refusal", "Why must you lie to me?");
        let liar = field082_registered_text(&g).unwrap();
        assert!(liar.contains("Why must you lie to me?"), "{liar}");
        assert_eq!(g.bag.count("POWDER_JAR"), 0);
        field029_scene_done(&mut g, "powder man native scene release");
        idle_frames(&mut g, 4);

        // …and with one he hands the jar over through `giveitem`.
        g.bag.add("BERRY_POUCH", 1);
        g.set_flag("FLAG_SYS_GOT_BERRY_POUCH");
        field029_tap(&mut g, GbButton::A);
        field029_choice(&mut g, "powder man live YES/NO");
        field029_tap(&mut g, GbButton::A); // YES
        // The jar, the fanfare and the two boxes the item std script owns
        // (`EventScript_ObtainedItem`), then his own "go crush" line: the
        // fanfare's wait is a *delay*, so the scene needs frames as well as
        // presses (M745).
        field029_scene_done(&mut g, "powder jar receipt / fanfare / original scene tail");
        assert_eq!(g.bag.count("POWDER_JAR"), 1);
        assert!(g.has_flag("FLAG_GOT_POWDER_JAR"), "his own flag");
        assert!(g.script_run.is_none(), "the whole scene ran out");
        field029_scene_done(&mut g, "powder man native scene release");
        idle_frames(&mut g, 4);

        // From then on he opens the exchange: the powder window + the list.
        field029_tap(&mut g, GbButton::A);
        field029_drive_until(&mut g, "powder vendor exchange list", |g|
            g.script_overlay_kind() == Some("list_menu"));
        assert_eq!(g.script_overlay_kind(), Some("list_menu"), "the exchange list");
        assert!(g.powder_window, "with his powder window beside it");
        assert_eq!(g.berry_powder, 0, "no Berry Crush in this world");
    }

    /// The Route 12 fishing house (`Route12_FishingHouse/scripts.inc:30-100`)
    /// runs from the corpus now (M774): the FISHING GURU's brother measures
    /// the party's MAGIKARP (`GetMagikarpSizeRecordInfo` + `ChoosePartyMon` +
    /// `CompareMagikarpSize`), keeps the biggest one in
    /// `VAR_MAGIKARP_SIZE_RECORD` and pays a NET BALL for a new record; the
    /// chart on the wall prints it.
    #[test]
    fn magikarp_size_record_flow() {
        let mut g = game_on("Route12_FishingHouse", 4, 5);
        g.set_flag("FLAG_GOT_SUPER_ROD"); // the corpus flag the script reads

        // The chart starts blank (`…_MagikarpRecordSign`).
        g.teleport(9, 2);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        let blank = field082_read_text(&mut g, "original blank wall chart");
        assert!(blank.contains("It's a blank chart of some sort."), "{blank}");
        field082_finish(&mut g, "close the wall chart before measuring");

        /// Talk to him with the party as it stands, walk the measuring page
        /// onto `want` and page the whole scene out; every box is collected.
        fn measure(g: &mut FireRedGame, want: usize, boxes: &mut Vec<String>) {
            press(g, GbButton::A);
            let mut on_page = false;
            let mut picked = false;
            for _ in 0..600 {
                if let Some(text) = field082_text_now(&g) {
                    if !boxes.contains(&text) {
                        boxes.push(text);
                    }
                }
                if g.menu.is_some() {
                    if !on_page {
                        on_page = true;
                        pump_menu_entry(g);
                        continue;
                    }
                    if !picked {
                        if g.menu.as_ref().is_some_and(|m| m.party_cursor != want) {
                            press(g, GbButton::Down);
                            continue;
                        }
                        picked = true;
                        press(g, GbButton::A);
                        continue;
                    }
                }
                if g.script_run.is_none() && g.dialogue.is_none() && g.menu.is_none() {
                    break;
                }
                if field082_text_now(g).is_some() {
                    press(g, GbButton::A);
                } else {
                    idle_frames(g, 1);
                }
            }
        }

        // No MAGIKARP in the party: he asks for one.
        g.teleport(4, 5);
        press(&mut g, GbButton::Up); // face him at (4,4)
        let mut boxes = Vec::new();
        measure(&mut g, 0, &mut boxes);
        assert!(
            boxes.iter().any(|t| t.contains("Try fishing with the SUPER ROD")),
            "{boxes:?}"
        );

        // A big MAGIKARP: personality 0x1234, perfect IVs → hash 0x3412 =
        // 13,330 → 30.3 inches. A new record, and the NET BALL with it.
        let mut karp = firered_data::Mon::new(&g.pokedex, "MAGIKARP", 20, &["SPLASH"]);
        karp.personality = 0x1234;
        karp.ivs = [15; 6];
        karp.hp = karp.max_hp;
        g.party = vec![karp];
        let mut boxes = Vec::new();
        measure(&mut g, 0, &mut boxes);
        let all = boxes.join(" | ");
        assert!(all.contains("Allow me to see it, quick!"), "{all}");
        assert!(all.contains("RED"), "the {{PLAYER}} token expands: {all}");
        assert!(all.contains("Whoa!"), "{all}");
        assert!(all.contains("30.3 inches!"), "{all}");
        assert!(all.contains("look forward to seeing greater"), "{all}");
        assert_eq!(g.bag.count("NET_BALL"), 1, "a new record pays");
        assert_eq!(
            g.vars.get(firered_data::size_record::MAGIKARP_RECORD_VAR),
            13_330,
            "the record var keeps the hash, not the size"
        );
        assert!(g.story_flags.iter().any(|f| f == "got_record_setting_magikarp"));

        // The same monster again: the tie line, no second reward.
        let mut boxes = Vec::new();
        measure(&mut g, 0, &mut boxes);
        let all = boxes.join(" | ");
        assert!(all.contains("This is the same size as the one"), "{all}");
        assert!(all.contains("30.3 inches?"), "{all}");
        assert_eq!(g.bag.count("NET_BALL"), 1, "no second NET BALL");

        // A small one (hash 0 → 10.2 inches) does not measure up.
        let mut small = firered_data::Mon::new(&g.pokedex, "MAGIKARP", 20, &["SPLASH"]);
        small.personality = 0;
        small.ivs = [0; 6];
        small.hp = small.max_hp;
        g.party = vec![small];
        let mut boxes = Vec::new();
        measure(&mut g, 0, &mut boxes);
        let all = boxes.join(" | ");
        assert!(all.contains("This one is 10.2 inches long"), "{all}");
        assert!(all.contains("30.3-inch one you brought before"), "{all}");

        // Picking something that is not a MAGIKARP is turned away
        // (`…_NotMagikarp`): the party page's second row.
        g.party.push(firered_data::Mon::new(
            &g.pokedex,
            "CHARMANDER",
            5,
            &["SCRATCH"],
        ));
        let mut boxes = Vec::new();
        measure(&mut g, 1, &mut boxes);
        let all = boxes.join(" | ");
        assert!(all.contains("doesn't look much like"), "{all}");

        // A save carrying only the original flag must still show its record.
        g.story_flags.retain(|flag| flag != "got_record_setting_magikarp");
        g.teleport(9, 2);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        let chart = field082_read_text(&mut g, "original Magikarp chart");
        assert_eq!(g.native_field_message.debug()["source"], "Route12_FishingHouse_Text_MostGiganticMagikarpXInches");
        assert!(chart.contains("The most gigantic MAGIKARP"), "{chart}");
        assert!(chart.contains("30.3 inches!"), "{chart}");
    }

    /// Six Island Water Path's HERACROSS lover
    /// (`SixIsland_WaterPath_House1/scripts.inc:3-76`): the same measuring
    /// scene with its own record var, NEST BALL and chart.
    #[test]
    fn heracross_size_record_flow() {
        let mut g = game_on("SixIsland_WaterPath_House1", 3, 5);

        /// Same page-walking driver as the MAGIKARP scene above: talk, walk
        /// the measuring page onto `want`, then page the whole scene out.
        fn measure(g: &mut FireRedGame, want: usize, boxes: &mut Vec<String>) {
            press(g, GbButton::A);
            let mut on_page = false;
            let mut picked = false;
            for _ in 0..600 {
                if let Some(text) = field082_text_now(&g) {
                    if !boxes.contains(&text) {
                        boxes.push(text);
                    }
                }
                if g.menu.is_some() {
                    if !on_page {
                        on_page = true;
                        pump_menu_entry(g);
                        continue;
                    }
                    if !picked {
                        if g.menu.as_ref().is_some_and(|m| m.party_cursor != want) {
                            press(g, GbButton::Down);
                            continue;
                        }
                        picked = true;
                        press(g, GbButton::A);
                        continue;
                    }
                }
                if g.script_run.is_none() && g.dialogue.is_none() && g.menu.is_none() {
                    break;
                }
                if field082_text_now(g).is_some() {
                    press(g, GbButton::A);
                } else {
                    idle_frames(g, 1);
                }
            }
        }

        press(&mut g, GbButton::Up); // the BEAUTY at (3,4)
        let mut boxes = Vec::new();
        measure(&mut g, 0, &mut boxes);
        assert!(
            boxes
                .iter()
                .any(|t| t.contains("Love it, need it, HERACROSS!")),
            "{boxes:?}"
        );

        // A big HERACROSS: personality 0x1234, perfect IVs → hash 0x3412 =
        // 13,330 → 50.5 inches. A new record, and the NEST BALL with it.
        let mut bug = firered_data::Mon::new(&g.pokedex, "HERACROSS", 20, &["TACKLE"]);
        bug.personality = 0x1234;
        bug.ivs = [15; 6];
        bug.hp = bug.max_hp;
        g.party = vec![bug];
        let mut boxes = Vec::new();
        measure(&mut g, 0, &mut boxes);
        let all = boxes.join(" | ");
        assert!(all.contains("That's a HERACROSS!"), "{all}");
        assert!(all.contains("may I measure how"), "{all}");
        assert!(all.contains("Eeeek, it's 50.5 inches!"), "{all}");
        assert!(all.contains("You deserve a reward!"), "{all}");
        assert!(all.contains("much, much bigger"), "{all}");
        assert_eq!(g.bag.count("NEST_BALL"), 1, "a new record pays");
        assert_eq!(
            g.vars.get(firered_data::size_record::HERACROSS_RECORD_VAR),
            13_330,
            "the record var keeps the hash, not the size"
        );
        assert!(
            g.story_flags
                .iter()
                .any(|f| f == "got_nest_ball_from_water_path_house_1")
        );

        // A smaller one afterwards prints both numbers and pays nothing
        // (`…_ItsXInchesYInchesWasBiggest`).
        let mut tiny = firered_data::Mon::new(&g.pokedex, "HERACROSS", 20, &["TACKLE"]);
        tiny.personality = 0;
        tiny.ivs = [0; 6];
        tiny.hp = tiny.max_hp;
        g.party = vec![tiny];
        let mut boxes = Vec::new();
        measure(&mut g, 0, &mut boxes);
        let all = boxes.join(" | ");
        assert!(all.contains("Oh, it's just 17.1 inches"), "{all}");
        assert!(all.contains("It was 50.5 inches, the biggest"), "{all}");
        assert_eq!(g.bag.count("NEST_BALL"), 1, "no second NEST BALL");

        // Old saves can carry just the legacy flag and their original size variable.
        g.flags.clear("FLAG_GOT_NEST_BALL_FROM_WATER_PATH_HOUSE_1");
        g.story_flags.retain(|flag| flag != "FLAG_GOT_NEST_BALL_FROM_WATER_PATH_HOUSE_1");
        g.teleport(9, 2);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        let chart = field082_read_text(&mut g, "original Heracross chart");
        assert_eq!(g.native_field_message.debug()["source"], "SixIsland_WaterPath_House1_Text_BiggestHeracrossIsXInches");
        assert!(chart.contains("The biggest HERACROSS"), "{chart}");
        assert!(chart.contains("50.5 inches!"), "{chart}");
    }

    /// The bag's own pockets are what `checkitemspace` tests
    /// (src/item.c:167-199): the fan club chairman cannot hand his voucher
    /// over to a full KEY ITEMS pocket, and it is his own refusal line that
    /// comes up.
    #[test]
    fn the_chairman_needs_room_for_the_voucher() {
        let mut g = game_on("VermilionCity_PokemonFanClub", 4, 4);
        // 30 distinct key items fill the pocket (include/constants/global.h:37).
        let keys: Vec<String> = firered_data::ItemDb::shared()
            .iter()
            .filter(|i| i.pocket.as_deref() == Some("KEY_ITEMS") && i.name != "BIKE_VOUCHER")
            .map(|i| i.name.clone())
            .collect();
        assert!(keys.len() >= firered_data::items::BAG_KEYITEMS_COUNT);
        for name in keys.iter().take(firered_data::items::BAG_KEYITEMS_COUNT) {
            assert!(g.bag.add(name, 1), "{name} fits");
        }
        assert!(!g.bag.can_add("BIKE_VOUCHER", 1), "the pocket is full");

        field029_tap(&mut g, GbButton::Right);
        field029_tap(&mut g, GbButton::A);
        until_choice(&mut g);
        field029_tap(&mut g, GbButton::A); // YES — but there is no room
        // The story box comes first; his `checkitemspace` row refuses after it.
        let log = field082_finish(&mut g, "chairman full pocket refusal").join(" | ");
        assert_eq!(g.bag.count("BIKE_VOUCHER"), 0, "nothing handed over");
        assert!(
            !g.has_flag("FLAG_GOT_BIKE_VOUCHER"),
            "and the story flag stays clear"
        );
        assert!(log.contains("Make room for this!"), "{log}");

        // Taking one key item out makes room, and the voucher goes through.
        let freed = keys[0].clone();
        g.bag.take(&freed);
        field029_tap(&mut g, GbButton::A);
        until_choice(&mut g);
        field029_tap(&mut g, GbButton::A); // YES
        field082_finish(&mut g, "chairman retry after making room");
        assert_eq!(g.bag.count("BIKE_VOUCHER"), 1);
        assert!(g.has_flag("FLAG_GOT_BIKE_VOUCHER"));
    }

    /// A stack that is already at 999 cannot take another
    /// (`quantity + count <= 999`, src/item.c:184/218) — the vending machine
    /// says so with its own line.
    #[test]
    fn the_vending_machine_needs_room_for_the_can() {
        let mut g = game_on("CeladonCity_DepartmentStore_Roof", 10, 4);
        g.text_speed = 2;
        assert!(g.bag.add("FRESH_WATER", 999));
        let money0 = g.money;
        g.actor.set_facing(Direction::Up);
        field082_tap(&mut g, GbButton::A);
        page_vending(&mut g);
        field082_tap(&mut g, GbButton::A);
        let text = field082_finish(&mut g, "original vending capacity refusal").join(" ");
        assert_eq!(g.bag.count("FRESH_WATER"), 999, "the can stayed inside");
        assert_eq!(g.money, money0, "and the money stayed in the wallet");
        assert!(text.contains("There's no more room for stuff!"), "{text}");
        assert_eq!(g.money_box, None);
    }

    /// M559 长尾：博物馆讲解员的自问自答 + 琥珀研究员的一次性馈赠
    /// (`PewterCity/scripts.inc:63-100`、`PewterCity_Museum_1F/scripts.inc:
    /// 139-157`).
    #[test]
    fn museum_guide_and_the_old_amber() {
        // The guide's YES is the fossils line.
        let mut g = game_on("PewterCity", 33, 18);
        field029_tap(&mut g, GbButton::Up); // the guide at (33,17)
        field029_tap(&mut g, GbButton::A);
        field029_choice(&mut g, "museum guide live YES/NO");
        field029_tap(&mut g, GbButton::A); // YES
        field029_text(&mut g, "guide YES -> fossils line", "Weren't those fossils from MT. MOON");
        let yes = field082_registered_text(&g).unwrap();
        assert!(yes.contains("Weren't those fossils from MT. MOON"), "{yes}");
        field029_close_box(&mut g, "museum native message close");

        // …and NO runs his lead-to-the-museum walk (M560): he walks the
        // player there, says his piece and goes back inside.
        let mut g = game_on("PewterCity", 33, 18);
        let start = g.actor.tile();
        field029_tap(&mut g, GbButton::Up);
        field029_tap(&mut g, GbButton::A);
        field029_choice(&mut g, "museum guide live YES/NO");
        field029_tap(&mut g, GbButton::Down); // NO
        field029_tap(&mut g, GbButton::A);
        field029_text(&mut g, "guide NO -> lead invitation", "You absolutely have to go!");
        let no = field082_registered_text(&g).unwrap();
        assert!(no.contains("You absolutely have to go!"), "{no}");
        field029_close_box(&mut g, "museum native message close");
        // The walk pair (guide + player) blocks the field: no input lands and
        // the movement is running. His `delay 10` runs before the pair starts.
        for _ in 0..60 {
            if !(!native_movement_pending(&g)) {
                break;
            }
            idle_frames(&mut g, 1);
        }
        assert!(!(!native_movement_pending(&g)), "both walkers are in flight");
        field029_text(&mut g, "guide walk -> museum arrival", "This is it, the MUSEUM."); // the pair + the museum line
        let museum = field082_registered_text(&g).unwrap();
        assert!(museum.contains("This is it, the MUSEUM."), "{museum}");
        field029_close_box(&mut g, "museum native message close");
        idle_frames(&mut g, 600); // his exit walk
        assert!((!native_movement_pending(&g)), "the exit walk is over");
        assert!(g.script_run.is_none(), "the scene is done");
        assert_ne!(g.actor.tile(), start, "the player walked with him");
        assert!(
            !on_field(&g).any(|n| n.script == "PewterCity_EventScript_MuseumGuide"),
            "he goes back inside"
        );
        // The script clears his object flag right after the `removeobject`
        // (`RemoveObjectEventByLocalIdAndMap` is what sets it,
        // src/event_object_movement.c:1520-1528), so he is only gone for this
        // visit: the next map load has him back at his spot.
        assert_ne!(
            g.flags.get("FLAG_HIDE_PEWTER_MUSEUM_GUIDE"),
            Some(true),
            "his object flag is clear again"
        );
        g.enter_map("PewterCity", 33, 18);
        assert!(
            on_field(&g).any(|n| n.script == "PewterCity_EventScript_MuseumGuide"),
            "he is back after the map loads again"
        );

        // The scientist hits the OLD AMBER over once and hides the display.
        let mut g = game_on("PewterCity_Museum_1F", 21, 4);
        let had_display = on_field(&g).any(|n| n.script == "PewterCity_Museum_1F_EventScript_OldAmber");
        assert!(had_display, "the amber is on display first");
        field029_tap(&mut g, GbButton::Up);
        field029_tap(&mut g, GbButton::A);
        // The scientist's own script (M752): the ask, the `removeobject` and
        // the key-item fanfare — so the scene is driven out, not just opened.
        field029_scene_done(&mut g, "scientist original Amber gift and fanfare");
        assert_eq!(g.bag.count("OLD_AMBER"), 1);
        assert!(g.story_flags.iter().any(|f| f == "got_old_amber"));
        assert!(
            !on_field(&g).any(|n| n.script == "PewterCity_Museum_1F_EventScript_OldAmber"),
            "the display is gone"
        );
        field029_close_box(&mut g, "museum native message close");
        field029_tap(&mut g, GbButton::A);
        field029_text(&mut g, "repeat Amber interaction", "Get the OLD AMBER checked!");
        let again = field082_registered_text(&g).unwrap();
        assert!(again.contains("Get the OLD AMBER checked!"), "{again}");
        assert_eq!(g.bag.count("OLD_AMBER"), 1, "only one");
    }

    /// M559 长尾：12 号路北闸门 2F 的小女孩给 TM27（`Route12_NorthEntrance_2F/
    /// scripts.inc:3-23`），之后只剩说明词。
    #[test]
    fn route12_gate_lass_gives_tm27() {
        let mut g = game_on("Route12_NorthEntrance_2F", 7, 6);
        field082_tap(&mut g, GbButton::Up);
        field082_tap(&mut g, GbButton::A);
        let offer = field082_read_text(&mut g, "original TM27 offer");
        assert!(offer.contains("ashes are stored in"), "{offer}");
        assert_eq!(g.bag.count("TM27"), 0, "offer is not an instant grant");
        let texts = field082_finish(&mut g, "original Lass gift").join(" ");
        assert!(texts.contains("received TM27"), "{texts}");
        assert!(texts.contains("RETURN"), "{texts}");
        assert_eq!(g.bag.count("TM27"), 1);
        assert_eq!(g.flags.get("FLAG_GOT_TM27"), Some(true));
        field082_tap(&mut g, GbButton::A);
        let again = field082_read_text(&mut g, "repeat TM27 explanation");
        assert!(again.contains("TM27 is a move called RETURN"), "{again}");
        field082_finish(&mut g, "repeat TM27 field release");
        assert_eq!(g.bag.count("TM27"), 1, "no second TM");

        let mut g = game_on("Route12_NorthEntrance_2F", 7, 6);
        assert!(g.bag.add("TM27", firered_data::items::MAX_ITEM_QUANTITY));
        field082_tap(&mut g, GbButton::Up);
        field082_tap(&mut g, GbButton::A);
        let texts = field082_finish(&mut g, "original TM27 full-stack refusal").join(" ");
        assert!(texts.contains("You don't have room for this."), "{texts}");
        assert_eq!(g.bag.count("TM27"), firered_data::items::MAX_ITEM_QUANTITY);
        assert_eq!(g.flags.get("FLAG_GOT_TM27"), Some(false));
    }

    /// M559 长尾：联盟门口的守卫三段台词（`IndigoPlateau_PokemonCenter_1F/
    /// scripts.inc:40-58`）。
    #[test]
    fn indigo_door_guard_three_states() {
        let mut g=indigo_guard_fixture(0,false,true);
        let before=indigo_guard_talk(&mut g,INDIGO_GUARD_GOOD);assert!(before.contains("face the"),"{before}");
        g.national_dex_magic=0xB9;g.vars.set("VAR_NATIONAL_DEX",0x6258);g.set_flag("FLAG_SYS_NATIONAL_DEX");
        g.enter_map("IndigoPlateau_PokemonCenter_1F",4,3);g.actor.set_facing(Direction::Up);
        let away=indigo_guard_talk(&mut g,INDIGO_GUARD_CLOSED);assert!(away.contains("LORELEI of the ELITE FOUR is"),"{away}");
        g.set_flag("FLAG_SYS_CAN_LINK_WITH_RS");g.enter_map("IndigoPlateau_PokemonCenter_1F",5,4);g.actor.set_facing(Direction::Up);
        let done=indigo_guard_talk(&mut g,INDIGO_GUARD_GOOD);assert!(done.contains("face the"),"{done}");
    }

    /// M559 长尾：通关后 Daisy 的按摩（`PalletTown_RivalsHouse/scripts.inc:
    /// 42-70`，`DaisyMassageServices` src/field_specials.c:2075-2079）。
    #[test]
    fn daisy_grooms_a_party_member() {
        let mut before_run = game_on("PalletTown", 12, 8);
        before_run.enter_map("PalletTown_RivalsHouse", 4, 4);
        field029_tap(&mut before_run, GbButton::Right);
        field029_tap(&mut before_run, GbButton::A);
        let before = field082_finish(&mut before_run, "Daisy pre-Champion greeting").join(" ");
        assert!(before.contains("TOWN MAP") || before.contains("LAB"), "{before}");

        let mut g = game_on("PalletTown", 12, 8);
        g.party[0].friendship = 70;
        g.set_flag("FLAG_SYS_GAME_CLEAR");
        g.vars.set("VAR_MAP_SCENE_PALLET_TOWN_RIVALS_HOUSE", 2);
        g.vars.set("VAR_MASSAGE_COOLDOWN_STEP_COUNTER", 500);
        g.enter_map("PalletTown_RivalsHouse", 10, 7);
        field029_tap(&mut g, GbButton::Up);
        field029_tap(&mut g, GbButton::A);
        let ask = field029_drive_until(&mut g, "Daisy groom YES/NO ready", field082_choice_ready).join(" ");
        assert!(ask.contains("Would you like me to groom one?"), "{ask}");
        field029_tap(&mut g, GbButton::A);
        field029_drive_until(&mut g, "Daisy original ChoosePartyMon opens", |g|
            g.menu.is_some() && g.script_overlay_kind() == Some("party"));
        for _ in 0..600 {
            if g.script_overlay_kind() != Some("party") { break; }
            field029_tap(&mut g, GbButton::A);
        }
        assert_eq!(g.script_overlay_kind(), None, "the pick answered");
        field082_finish(&mut g, "Daisy selected-mon groom and fanfare complete");
        assert_eq!(g.party[0].friendship, 73, "FRIENDSHIP_EVENT_MASSAGE is +3");
        assert_eq!(g.vars.get("VAR_MASSAGE_COOLDOWN_STEP_COUNTER"), 0);
        let daisy = g.npcs.iter().find(|n| n.active && n.script.ends_with("EventScript_Daisy")).unwrap().tile();
        g.actor.place(daisy.0, daisy.1 + 1, Direction::Up);
        field029_tap(&mut g, GbButton::A);
        let rating = field082_finish(&mut g, "Daisy cooldown friendship rating").join(" ")
            .split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(rating.contains("see your first POKéMON?"), "{rating}");
        assert!(rating.contains("not quite familiar"), "friendship 73 is tier 2: {rating}");
    }
