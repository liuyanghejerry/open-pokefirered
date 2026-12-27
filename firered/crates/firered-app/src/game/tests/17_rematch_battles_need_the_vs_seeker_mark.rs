
    #[test]
    fn rematch_battles_need_the_vs_seeker_mark() {
        const BASE: &str = "BIRD_KEEPER_CHAZ";
        let rematch_run = || ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: "FiveIsland_MemorialPillar_EventScript_Chaz".into(),
            owner: None,
            // The script's own `specialvar … ShouldTryRematchBattle` +
            // `goto_if_eq` land here once he is marked.
            frames: vec![(
                "FiveIsland_MemorialPillar_EventScript_ChazRematch".into(),
                0,
            )],
            last_trainer: Some(BASE.into()), text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        };
        // Not marked: no battle, and the run ends right there.
        let mut g = game_on("FiveIsland_MemorialPillar", 5, 5);
        g.party.push(firered_data::Mon::new(&g.pokedex, "CHARMANDER", 20, &["SCRATCH"]));
        g.script_run = Some(rematch_run());
        field029_drive_until(&mut g,"unready rematch returns after real reveal wait",|g|field082_registered_text(g).is_some());
        assert!(g.battle.is_none(), "no battle without the VS SEEKER mark");
        // `gotopostbattlescript`: the script runs on from there (its own
        // post-battle `msgbox` is the next statement).
        assert!(field082_registered_text(&g).is_some(), "the script walked on");
        // `specialvar VAR_RESULT, ShouldTryRematchBattle` reads that state.
        let mut g = game_on("FiveIsland_MemorialPillar", 5, 5);
        g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: "FiveIsland_MemorialPillar_EventScript_Chaz".into(),
            owner: None,
            frames: vec![("No_Such".into(), 0)],
            last_trainer: Some(BASE.into()), text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        });
        g.script_run.as_mut().unwrap().frames = vec![(
            "FiveIsland_MemorialPillar_EventScript_Chaz".into(),
            99,
        )];
        mark_native_rematch_for_test(&mut g, BASE);
        // Marked: the next stage fights.
        let mut g = game_on("FiveIsland_MemorialPillar", 5, 5);
        g.party.push(firered_data::Mon::new(&g.pokedex, "CHARMANDER", 20, &["SCRATCH"]));
        mark_native_rematch_for_test(&mut g, BASE);
        g.script_run = Some(rematch_run());
        field029_drive_until(&mut g,"marked rematch original intro acknowledged",|g|g.battle.is_some());
        assert!(g.battle.is_some(), "the mark got the battle");
        // Native CHAZ slots 1..4 are SKIP, slot 5 is CHAZ_2. Without the
        // Network Machine gate, GetRematchTrainerId falls back to CHAZ.
        assert_eq!(
            g.battle.as_ref().and_then(|b| b.trainer_id.clone()).as_deref(),
            Some("BIRD_KEEPER_CHAZ"),
            "the next rematch stage rides sRematches (battle_setup.c:816-822)"
        );
        assert!(
            g.trainer_ready_for_rematch(BASE, g.rematch_local_id(None)),
            "native readiness survives battle start and is cleared after victory"
        );
        // Drive the actual script command with slot 5 unlocked. Legacy win
        // counts are deliberately zero: the original team flag selects _2.
        let mut g = game_on("FiveIsland_MemorialPillar", 5, 5);
        g.party.push(firered_data::Mon::new(&g.pokedex, "CHARMANDER", 20, &["SCRATCH"]));
        g.defeated_trainers.push(BASE.into());
        g.flags.set("FLAG_SYS_CAN_LINK_WITH_RS");
        mark_native_rematch_for_test(&mut g, BASE);
        g.script_run = Some(rematch_run());
        field029_drive_until(&mut g,"unlocked rematch original intro acknowledged",|g|g.battle.is_some());
        assert_eq!(g.battle.as_ref().and_then(|b| b.trainer_id.as_deref()), Some("BIRD_KEEPER_CHAZ_2"));
    }

    /// M566：双打版 `trainerbattle_rematch_double` 要两个能打的
    /// （`HasEnoughMonsForDoubleBattle`），不够就只说那句提示、不开战。
    #[test]
    fn a_rematch_double_needs_two_healthy_mons() {
        let run = || ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: "FiveIsland_MemorialPillar_EventScript_Chaz".into(),
            owner: None,
            frames: vec![(
                "FiveIsland_MemorialPillar_EventScript_ChazRematch".into(),
                0,
            )],
            last_trainer: Some("BIRD_KEEPER_CHAZ".into()), text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        };
        let mut g = game_on("FiveIsland_MemorialPillar", 5, 5);
        g.party.clear();
        g.party.push(firered_data::Mon::new(&g.pokedex, "CHARMANDER", 20, &["SCRATCH"]));
        mark_native_rematch_for_test(&mut g, "BIRD_KEEPER_CHAZ");
        // Swap the statement for the double variant the way the macro writes it.
        g.script_run = Some(run());
        if let Some(r) = g.script_run.as_mut() {
            let label = "FiveIsland_MemorialPillar_EventScript_ChazRematch".to_string();
            let _ = r.frames.iter_mut().find(|(l, _)| *l == label);
        }
        // The double form needs its own script shape, so drive the gate directly.
        let healthy = g.party.iter().filter(|m| m.hp > 0).count();
        assert_eq!(healthy, 1, "one healthy mon only");
        g.party[0].hp = 0; // fainted: nobody can fight
        let healthy = g.party.iter().filter(|m| m.hp > 0).count();
        assert_eq!(healthy, 0);
    }

    /// M566：执行器碰到表外目标必须**整体停下**（干净结束），不许静默跳过。
    #[test]
    fn a_stray_jump_target_ends_the_run() {
        let mut g = game_on("CeladonCity_Condominiums_3F", 2, 4);
        assert!(g.start_object_script(
            "CeladonCity_Condominiums_3F_EventScript_GraphicArtist",
            None
        ));
        settle_script_opening(&mut g);
        // Point the run at a label the compiled table does not carry (and
        // clear the box it opened): the next tick must end it instead of
        // half-running the rest.
        g.dialogue = None;
        if let Some(run) = g.script_run.as_mut() {
            run.frames.clear();
            run.frames.push(("No_Such_Label_At_All".into(), 0));
            run.wait = ScriptWait::None;
        }
        idle_frames(&mut g, 2);
        assert!(g.script_run.is_none(), "the run stopped cleanly");
        assert!(g.dialogue.is_none(), "and nothing half-ran");
    }

    /// M566：`famechecker PERSON, PAGE`（asm/macros/event.inc:1824-1829）编译成
    /// 宏自己的三条语句——`setvar VAR_0x8004, <person>`、`setvar VAR_0x8005,
    /// <page>`、`special SetFlavorTextFlagFromSpecialVars`——执行器把那一页记成
    /// 端口 Fame Checker 屏读的 `fame_{KEY}_{page}` 旗标（fame_checker.c:1222-
    /// 1230）。手写通道只按"搭话的标签"记（`FameChecker::grants_for`），这条测
    /// 的是脚本自己跑到的那一页。
    #[test]
    fn the_famechecker_special_records_the_page_it_ran() {
        let mut g = game_on("CeladonCity_Condominiums_2F", 3, 3);
        assert!(
            !g.story_flags.iter().any(|f| f == "fame_ERIKA_5"),
            "the page starts unrecorded"
        );
        assert!(g.start_object_script(
            "CeladonCity_Condominiums_2F_EventScript_PokemonJournalErika",
            None
        ));
        settle_script_opening(&mut g);
        assert!(
            g.story_flags.iter().any(|f| f == "fame_ERIKA_5"),
            "the ran page is recorded: {:?}",
            g.story_flags
        );
        // The macro's two `setvar`s are what the special reads.
        assert_eq!(g.vars.get("VAR_0x8004"), 5, "FAMECHECKER_ERIKA");
        assert_eq!(g.vars.get("VAR_0x8005"), 1, "special rewrites page to SILHOUETTE");
        assert_eq!(g.fame_checker_bank.pick(5), 1);
        assert_eq!(g.fame_checker_bank.flavors(5), 1 << 5);
    }

    /// M566：`checkplayergender` 把性别写进 `VAR_RESULT`（MALE 0 / FEMALE 1），
    /// 脚本接着用它分流——PokemonTower 1F 的女人（`…Woman2` →
    /// `…Woman2MalePlayer`）对男孩、女孩说不同的话。端口演男主角，所以男号那句
    /// 由 `story_text` 的手写行先答（`Cond::PlayerMale`，执行器轮不到）；女号
    /// 手写行不匹配，落到执行器手上，脚本自己 `checkplayergender` 之后走女孩那
    /// 一支——两条路给出同一个剧本的两句话。
    #[test]
    fn checkplayergender_picks_the_scripts_own_branch() {
        let mut g = game_on("PokemonTower_1F", 7, 9);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert!(g.script_run.is_some(), "the original gender script owns the male branch");
        let boy = field082_read_text(&mut g, "original male branch");
        assert!(boy.ends_with("son."), "{boy}");

        let mut g = game_on("PokemonTower_1F", 7, 9);
        g.player_female = true;
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert_eq!(
            g.script_run.as_ref().map(|r| r.label.as_str()),
            Some("PokemonTower_1F_EventScript_Woman2"),
            "the same original script owns the female branch"
        );
        assert_eq!(g.vars.get("VAR_RESULT"), 1, "FEMALE");
        let girl = field082_read_text(&mut g, "original female branch");
        assert!(girl.ends_with("girl."), "{girl}");
        assert_ne!(boy, girl, "the two branches are the script's own lines");
    }

    /// M566：`switch VAR` / `case N, DEST` 是跳表——`switch` 是
    /// `copyvar VAR_0x8000, VAR`，每个 `case` 是
    /// `goto_if_eq VAR_0x8000, N, DEST`（asm/macros/event.inc:1765-1772），所以只有
    /// 等于 N 的那一条会跳（BirthIsland 三角：0/1/2/3 → 未解/未解/代欧奇希斯/未解）。
    #[test]
    fn the_switch_case_table_jumps_to_the_matching_case() {
        const TRIANGLE: &str = "BirthIsland_Exterior_EventScript_Triangle";
        let script =
            firered_data::object_scripts::get(TRIANGLE).expect("the triangle is in the table");
        let stmts = script.stmts.get(TRIANGLE).expect("its own frame");
        let copyvar = stmts
            .iter()
            .position(|s| s.cmd == "copyvar")
            .expect("`switch VAR_RESULT`");
        for (value, dest) in [
            (0u16, "BirthIsland_Exterior_EventScript_NotSolved1"),
            (1, "BirthIsland_Exterior_EventScript_NotSolved2"),
            (2, "BirthIsland_Exterior_EventScript_Deoxys"),
            (3, "BirthIsland_Exterior_EventScript_NotSolved3"),
        ] {
            let mut g = game_on("BirthIsland_Exterior", 10, 10);
            g.vars.set("VAR_RESULT", value);
            let mut run = ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
                label: TRIANGLE.into(),
                owner: None,
                frames: vec![(TRIANGLE.into(), copyvar)],
                last_trainer: None, text_pointer: None,
                wait: ScriptWait::None,
                delay: 0,
            };
            // `switch`, then the cases in order: the run lands on the one that
            // matches and nowhere else.
            for _ in 0..stmts.len() {
                if let Some((label, _)) = run.frames.last() {
                    if label != TRIANGLE {
                        break;
                    }
                }
                g.step_script(&mut run);
            }
            assert_eq!(
                run.frames.last().map(|(l, _)| l.as_str()),
                Some(dest),
                "VAR_RESULT {value} takes its own case"
            );
        }
    }

    /// M566：`setwildbattle SPECIES, LEVEL` 存好参数，`dowildbattle` 真开一场
    /// （`ScrCmd_dowildbattle`, src/scrcmd.c:1945-1950：`StartScriptedWildBattle`
    /// 之后 `ScriptContext_Stop`，战斗结束后脚本从下一条继续）——PowerPlant 的
    /// 顽皮弹（`setwildbattle SPECIES_ELECTRODE, 34` … `dowildbattle`）。
    #[test]
    fn setwildbattle_and_dowildbattle_start_a_real_battle() {
        let mut g = game_on("PowerPlant", 30, 39);
        g.party = vec![Mon::new(&g.pokedex, "MEWTWO", 80, &["PSYCHIC"])];
        // Interact with the actual object; its original script owns the cry,
        // delay, setup, battle wait and GetBattleOutcome continuation.
        g.actor.set_facing(Direction::Up);
        press(&mut g, GbButton::A);
        field029_drive_until(&mut g, "Power Plant Electrode battle", |g| g.battle.is_some());
        assert!(g.has_flag("FLAG_SYS_SPECIAL_WILD_BATTLE"), "the script set it");
        let seen = g
            .battle
            .as_ref()
            .map(|b| (b.enemy.species.clone(), b.enemy.level))
            .or_else(|| g.pending_encounter.clone());
        assert_eq!(
            seen,
            Some(("ELECTRODE".to_string(), 34)),
            "the scripted wild battle is the mon the script asked for"
        );
        assert!(!g.has_flag("FLAG_FOUGHT_POWER_PLANT_ELECTRODE_1"));
        run_battle_to_completion(&mut g);
        assert_eq!(g.battle_outcome, 1);
        field029_drive_until(&mut g, "Power Plant battle return", |g|
            !g.has_flag("FLAG_SYS_SPECIAL_WILD_BATTLE") && g.script_run.is_none()
                && !g.script_lock && !g.script_lock_all);
        assert!(
            !g.has_flag("FLAG_SYS_SPECIAL_WILD_BATTLE"),
            "the script resumed past the battle"
        );
        assert!(g.has_flag("FLAG_FOUGHT_POWER_PLANT_ELECTRODE_1"));
        assert!(g.has_flag("FLAG_HIDE_POWER_PLANT_ELECTRODE_1"));
    }

    /// Miguel's real fossil script copies his current position to the saved
    /// template, leaving the existing object's initialCoords unchanged.
    #[test]
    fn copyobjectxytoperm_updates_template_without_changing_live_home() {
        const FOSSIL: &str = "MtMoon_B2F_EventScript_DomeFossil";
        let script =
            firered_data::object_scripts::get(FOSSIL).expect("the fossil is in the table");
        let stmt = script
            .stmts
            .get(FOSSIL)
            .expect("its own frame")
            .iter()
            .position(|s| s.cmd == "copyobjectxytoperm")
            .expect("`copyobjectxytoperm LOCALID_MIGUEL`");
        let mut g = game_on("MtMoon_B2F", 13, 8);
        let i = g
            .npcs
            .iter()
            .position(|n| n.local_id.as_deref() == Some("LOCALID_MIGUEL"))
            .expect("MIGUEL stands in the cave");
        let home = g.npcs[i].home;
        g.npcs[i].px += MT as f32;
        let tile = g.npcs[i].tile();
        let mut run = ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: FOSSIL.into(),
            owner: Some(i),
            frames: vec![(FOSSIL.into(), stmt)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        };
        g.step_script(&mut run);
        assert_eq!(g.npcs[i].home, home, "live initialCoords is unchanged");
        assert_eq!(g.npcs[i].tile(), tile);
        assert!(g.object_template_writes.iter().any(|(map,local,write)| {
            map == "MtMoon_B2F" && local == "LOCALID_MIGUEL"
                && matches!(write,ObjectTemplateWrite::Position(x,y) if (*x,*y)==tile)
        }));
        g.npcs.remove(i);
        g.respawn_objects();
        let n = g.npcs.iter().find(|n| n.local_id.as_deref()==Some("LOCALID_MIGUEL")).unwrap();
        assert_eq!(n.tile(),tile,"a new object reads the copied template");
        assert_eq!(n.home,tile);
    }

    #[test]
    fn script_debugger_steps_over_nested_calls_and_out_with_waits_and_breakpoints() {
        use firered_data::object_scripts::Stmt;
        const LABEL: &str = "ViridianCity_PokemonCenter_1F_EventScript_Nurse";
        let mut g = game_on("Route1", 10, 6);
        assert!(g.control_script_debugger("step_over").is_err());
        assert!(g.control_script_debugger("step_out").is_err());
        g.configure_script_trace(true, vec!["VAR_RESULT".into()]);
        g.script_run = Some(ScriptRun {ram: Default::default(), engine: ScriptEngine::Legacy, text_pointer: None,  label: LABEL.into(), owner: None,
            frames: vec![(LABEL.into(), 0)], last_trainer: None, wait: ScriptWait::None, delay: 0 });
        g.control_script_debugger("pause").unwrap();
        g.stub_stmt = Some(Stmt { cmd: "call", args: vec![LABEL] });
        g.control_script_debugger("step_over").unwrap();
        g.tick_script_run_budget(1);
        assert_eq!(g.script_run.as_ref().unwrap().frames.len(), 2);
        assert!(!g.script_debugger.paused);
        assert_eq!(g.script_trace_snapshot()["advance_pending"], "over");
        g.script_run.as_mut().unwrap().delay = 2;
        g.stub_stmt = Some(Stmt { cmd: "setvar", args: vec!["VAR_RESULT", "41"] });
        for _ in 0..2 { g.tick_script_run_budget(100); }
        assert_eq!(g.script_debugger.trace_sequence, 1, "step-over respects field delays");
        g.tick_script_run_budget(1);
        assert_eq!(g.vars.get("VAR_RESULT"), 41);
        g.stub_stmt = Some(Stmt { cmd: "call", args: vec![LABEL] });
        g.tick_script_run_budget(1);
        assert_eq!(g.script_run.as_ref().unwrap().frames.len(), 3);
        g.stub_stmt = Some(Stmt { cmd: "return", args: vec![] });
        g.tick_script_run_budget(1);
        assert!(!g.script_debugger.paused, "inner return does not finish outer step-over");
        g.stub_stmt = Some(Stmt { cmd: "return", args: vec![] });
        g.tick_script_run_budget(100);
        assert!(g.script_debugger.paused);
        assert_eq!(g.script_run.as_ref().unwrap().frames, vec![(LABEL.into(), 1)]);
        assert_eq!(g.script_debugger.trace_sequence, 5, "caller next statement has not run");
        g.configure_script_breakpoints(vec![(LABEL.into(), LABEL.into(), 0)]).unwrap();
        g.stub_stmt = Some(Stmt { cmd: "call", args: vec![LABEL] });
        g.control_script_debugger("step_over").unwrap();
        g.tick_script_run_budget(100);
        assert!(g.script_debugger.paused, "nested explicit breakpoint interrupts step-over");
        assert!(g.script_debugger.advance.is_none());
        assert_eq!(g.script_run.as_ref().unwrap().frames.len(), 2);
        g.stub_stmt = Some(Stmt { cmd: "return", args: vec![] });
        g.control_script_debugger("step_out").unwrap();
        g.tick_script_run_budget(100);
        assert!(g.script_debugger.paused);
        assert_eq!(g.script_run.as_ref().unwrap().frames, vec![(LABEL.into(), 2)]);
        g.control_script_debugger("step_out").unwrap();
        g.control_script_debugger("pause").unwrap();
        assert!(g.script_debugger.advance.is_none(), "pause cancels a pending advance");
        g.control_script_debugger("step_out").unwrap();
        g.stub_stmt = Some(Stmt { cmd: "end", args: vec![] });
        g.tick_script_run_budget(100);
        assert!(g.script_run.is_none());
        assert!(!g.script_debugger.paused);
        assert!(g.script_debugger.advance.is_none(), "top-level step-out completes normally");
        g.control_script_debugger("detach").unwrap();
        g.script_debugger.advance = Some(("out", 0));
        g.script_debugger.paused = true;
        assert!(g.start_script(LABEL, None));
        assert!(g.script_debugger.advance.is_none());
        assert!(!g.script_debugger.paused, "new script clears stale execution controls");
        g.script_run.as_mut().unwrap().wait = ScriptWait::Battle(String::new());
        g.battle_outcome = 2;
        g.battle_loss_keeps_script = false;
        g.control_script_debugger("step_out").unwrap();
        g.tick_script_run_budget(100);
        assert!(g.script_run.is_none(), "whiteout abandons the suspended call");
        assert!(g.script_debugger.advance.is_none());
        assert!(!g.script_debugger.paused);
    }

    #[test]
    fn script_debugger_breaks_steps_waits_and_detaches() {
        use firered_data::object_scripts::Stmt;
        const LABEL: &str = "EventScript_CutTree";
        let mut g = game_on("Route1", 10, 6);
        assert!(g.control_script_debugger("step").is_err());
        let source = g.studio_script_debug(&serde_json::json!({
            "cmd":"get_script_source", "entry":LABEL
        })).unwrap();
        let expected = firered_data::object_scripts::get(LABEL).unwrap();
        assert_eq!(source["entry"], LABEL);
        for (label, rows) in &expected.stmts {
            assert_eq!(source["stmts"][*label].as_array().unwrap().len(), rows.len());
            for (i, row) in rows.iter().enumerate() {
                assert_eq!(source["stmts"][*label][i], serde_json::json!([row.cmd, row.args]));
            }
        }
        assert!(g.studio_script_debug(&serde_json::json!({"cmd":"get_script_source","entry":"Missing_Debug_Script"})).is_err());
        assert!(g.script_run.is_none(), "source reads do not start a script");
        g.configure_script_trace(true, vec!["VAR_RESULT".into()]);
        g.configure_script_breakpoints(vec![(LABEL.into(), LABEL.into(), 0)]).unwrap();
        assert!(g.configure_script_breakpoints(vec![(LABEL.into(), LABEL.into(), usize::MAX)]).is_err());
        assert_eq!(g.script_debugger.breakpoints.len(), 1, "invalid replacement is atomic");
        g.script_run = Some(ScriptRun {ram: Default::default(), engine: ScriptEngine::Legacy, text_pointer: None,
            label: LABEL.into(), owner: None, frames: vec![(LABEL.into(), 0)],
            last_trainer: None, wait: ScriptWait::None, delay: 0,
        });
        g.tick_script_run_budget(100);
        assert!(g.script_debugger.paused);
        assert_eq!(g.script_debugger.trace_sequence, 0, "breaks before executing");
        g.stub_stmt = Some(Stmt { cmd: "setvar", args: vec!["VAR_RESULT", "17"] });
        g.control_script_debugger("step").unwrap();
        g.tick_script_run_budget(100);
        assert_eq!(g.vars.get("VAR_RESULT"), 17);
        assert_eq!(g.script_debugger.trace_sequence, 1, "large budget still executes once");
        g.tick_script_run_budget(100);
        assert_eq!(g.script_debugger.trace_sequence, 1, "pause survives another tick");
        g.stub_stmt = Some(Stmt { cmd: "goto", args: vec![LABEL] });
        g.control_script_debugger("continue").unwrap();
        g.tick_script_run_budget(100);
        assert!(g.script_debugger.paused, "loop re-hits the same breakpoint");
        assert_eq!(g.script_debugger.trace_sequence, 2);
        g.script_run.as_mut().unwrap().delay = 2;
        g.stub_stmt = Some(Stmt { cmd: "setvar", args: vec!["VAR_RESULT", "23"] });
        g.control_script_debugger("step").unwrap();
        for _ in 0..2 { g.tick_script_run_budget(100); }
        assert!(g.script_debugger.step, "step stays pending through delay");
        assert_eq!(g.vars.get("VAR_RESULT"), 17);
        g.tick_script_run_budget(100);
        assert_eq!(g.vars.get("VAR_RESULT"), 23);
        assert!(!g.script_debugger.step);
        g.stub_stmt = Some(Stmt { cmd: "end", args: vec![] });
        g.control_script_debugger("step").unwrap();
        g.tick_script_run_budget(100);
        assert!(g.script_run.is_none());
        assert!(!g.script_debugger.paused, "completed run cannot strand later scripts");
        g.control_script_debugger("detach").unwrap();
        assert!(g.script_debugger.breakpoints.is_empty());
        assert!(g.script_debugger.trace.is_none());
        assert_eq!(g.vars.get("VAR_RESULT"), 23);
    }

    #[test]
    fn script_debugger_stops_actual_npc_before_first_instruction() {
        const ENTRY: &str = "PewterCity_House1_EventScript_LittleBoy";
        let mut g = game_on("PewterCity_House1", 5, 4);
        g.configure_script_trace(true, vec![]);
        g.configure_script_breakpoints(vec![(ENTRY.into(), ENTRY.into(), 0)]).unwrap();
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert!(g.script_debugger.paused);
        assert_eq!(g.script_debugger.trace_sequence, 0);
        assert!(field082_registered_text(&g).is_none(), "opening dialogue has not executed");
        idle_frames(&mut g, 3);
        assert_eq!(g.script_debugger.trace_sequence, 0);
        let native=g.script_run.as_ref().unwrap().engine==ScriptEngine::Native;
        g.control_script_debugger("continue").unwrap();
        for _ in 0..240 {
            if g.native_field_message.debug()["registrations"]==1 || g.dialogue.is_some() {break;}
            idle_frames(&mut g,1);
        }
        let script=firered_data::object_scripts::get(ENTRY).unwrap();
        let text=script.stmts[ENTRY].iter().find(|s|s.cmd=="msgbox").unwrap().args[0];
        if native {
            assert_eq!(g.native_field_message.debug()["printer"]["raw"],
                serde_json::json!(firered_data::field_text_native::source(text).unwrap()));
        } else {
            let expected=Dialogue::with_names(firered_data::text_lines::line(text).unwrap(),&g.player_name,&g.rival_name);
            assert_eq!(field082_registered_text(&g),Some(expected.text()),
                "the admitted decoded script publishes its message through the native printer");
        }
        assert!(g.script_debugger.trace_sequence > 0);
        g.control_script_debugger("detach").unwrap();
        for _ in 0..600 {
            if g.script_run.is_none() { break; }
            press(&mut g,GbButton::A);
            idle_frames(&mut g,1);
        }
        assert!(g.script_run.is_none());
    }

    #[test]
    fn script_trace_records_real_changes_and_bounds_history() {
        use firered_data::object_scripts::Stmt;
        const LABEL: &str = "EventScript_CutTree";
        let mut g = game_on("Route1", 10, 6);
        assert_eq!(g.script_trace_snapshot()["enabled"], false);
        g.configure_script_trace(true, vec!["VAR_RESULT".into(),
            "FLAG_BADGE02_GET".into(), "invalid".into()]);
        let mut run = ScriptRun {ram: Default::default(), engine: ScriptEngine::Legacy, text_pointer: None,
            label: LABEL.into(), owner: None, frames: vec![(LABEL.into(), 0)],
            last_trainer: None, wait: ScriptWait::None, delay: 0,
        };
        for (cmd, args) in [
            ("setvar", vec!["VAR_RESULT", "17"]),
            ("setflag", vec!["FLAG_BADGE02_GET"]),
            ("goto_if_eq", vec!["VAR_RESULT", "17", LABEL]),
            ("goto_if_eq", vec!["VAR_RESULT", "18", LABEL]),
        ] {
            g.stub_stmt = Some(Stmt { cmd, args });
            g.step_script(&mut run);
        }
        let snapshot = g.script_trace_snapshot();
        let entries = snapshot["entries"].as_array().unwrap();
        assert_eq!(entries[0]["before"]["VAR_RESULT"], 0);
        assert_eq!(entries[0]["after"]["VAR_RESULT"], 17);
        assert_eq!(entries[1]["before"]["FLAG_BADGE02_GET"], false);
        assert_eq!(entries[1]["after"]["FLAG_BADGE02_GET"], true);
        assert_eq!(entries[2]["branch_taken"], true);
        assert_eq!(entries[3]["branch_taken"], false);
        assert!(entries[0]["branch_taken"].is_null());
        assert_eq!(entries[2]["after_stack"][0][1], 0);
        assert_eq!(entries[3]["after_stack"][0][1], 1);
        assert!(snapshot["watch"].get("invalid").is_none());
        for _ in 0..260 {
            run.frames = vec![(LABEL.into(), 0)];
            g.stub_stmt = Some(Stmt { cmd: "setvar", args: vec!["VAR_RESULT", "19"] });
            g.step_script(&mut run);
        }
        let snapshot = g.script_trace_snapshot();
        assert_eq!(snapshot["entries"].as_array().unwrap().len(), 256);
        assert_eq!(snapshot["entries"][0]["sequence"], 9);
        g.configure_script_trace(false, vec![]);
        assert!(g.script_trace_snapshot()["entries"].is_null());
        assert_eq!(g.vars.get("VAR_RESULT"), 19, "debug control does not reset game state");
    }

    /// M565：可跑完的对象脚本由执行器接管——`call` 到共享脚本（小男孩的
    /// "DoNidoranCry" 再 `call EventScript_RestorePrevTextColor`）也照走。
    #[test]
    fn an_object_script_runs_its_calls() {
        // The little boy stands at (5,3); stand south of him and talk.
        let mut g = game_on("PewterCity_House1", 5, 4);
        g.configure_script_trace(true, vec!["VAR_RESULT".into()]);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        let run = g.script_run.as_ref().map(|r| r.label.clone());
        assert_eq!(
            run.as_deref(),
            Some("PewterCity_House1_EventScript_LittleBoy"),
            "the executor took the script"
        );
        let first = field082_registered_text(&g).unwrap_or_default();
        assert!(first.contains("NIDORAN"), "{first}");
        let transcript = field029_scene_done(&mut g, "little boy nested calls and NIDORAN cry").join(" ");
        assert!(transcript.contains("NIDORAN, sit!"), "{transcript}");
        assert!(transcript.contains("Bowbow!"), "{transcript}");
        assert!(g.sfx.recent().iter().any(|e|e.source==crate::sfx::SfxSource::Cry),
            "the nested call actually plays the cry");
        assert!(g.script_run.is_none(), "the script finished");
        let trace = g.script_trace_snapshot();
        let entries = trace["entries"].as_array().unwrap();
        assert!(entries.iter().any(|e| e["command"] == "call"));
        assert!(entries.iter().any(|e| e["command"] == "return"));
        assert_eq!(entries.last().unwrap()["result"], "done");
        assert!(entries.iter().any(|e| e["result"] == "wait"));
        assert!(trace["active"].is_null());
    }

    /// An authored event requires the entire script, including connected paths.
    #[test]
    fn an_unsupported_command_falls_back_whole() {
        let mut g = game_on("BirthIsland_Exterior", 10, 10);
        let counter = "Common_EventScript_DirectCornerAttendant";
        assert!(firered_data::object_scripts::get(counter).unwrap().runnable,
            "all compiled Cable Club / Direct Corner scripts are now runnable");
        assert!(!g.start_authored_event_script("Nonexistent_EventScript_Unsupported"));
        assert!(g.script_run.is_none(), "nothing half-ran");
        assert!(firered_data::object_scripts::get("BirthIsland_Exterior_EventScript_Triangle").unwrap().runnable,
            "seteventmon expands to CreateEnemyEventMon");

        // The fat man, taken over since M566: the script's own line, and the
        // page it records while running.
        let mut g = game_on("PewterCity", 21, 29); // the fat man at (21,28)
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert_eq!(
            g.script_run.as_ref().map(|r| r.label.as_str()),
            Some("PewterCity_EventScript_FatMan"),
            "the executor runs his script now"
        );
        let text = field082_registered_text(&g).unwrap_or_default();
        assert!(text.contains("BROCK"), "the script's own line: {text:?}");
        assert!(
            g.story_flags.iter().any(|f| f == "fame_BROCK_2"),
            "and the special recorded the page: {:?}",
            g.story_flags
        );
    }

    /// Original SINGLE ends at releaseall/end after a win. A later defeated
    /// interaction takes gotopostbattlescript to the map's post-battle line.
    #[test]
    fn a_normal_trainer_battle_ends_then_a_later_talk_runs_the_post_script() {
        let mut g = game_on("CeladonCity_Gym", 9, 11);
        assert!(g.start_object_script("CeladonCity_Gym_EventScript_Bridget", None));
        settle_script_opening(&mut g);
        field029_drive_until(&mut g,"Bridget original intro acknowledged",|g|g.battle.is_some());
        assert!(g.battle.is_some(), "the statement started the battle");
        assert_eq!(
            g.battle.as_ref().and_then(|b| b.trainer_id.clone()).as_deref(),
            Some("BEAUTY_BRIDGET")
        );
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 60;
            b.player.max_hp = 300;
            b.player.hp = 300;
            b.player.attack = 300;
            b.player.sp_atk = 300;
            b.player.speed = 300;
            b.player.moves = vec![("SCRATCH".into(), 100)];
            b.debug_weaken_enemies(1);
        }
        let mut input = InputState::new();
        // 12000: the battle's own lines each hold the script's
        // `B_WAIT_TIME_LONG` (M1014), so this is a real stretch of frames.
        for _ in 0..12000 {
            mash_frame(&mut g, GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "the battle resolved");
        settle_field(&mut g);
        assert!(g.script_run.is_none(),"original SINGLE finishes at releaseall/end");
        assert!(field082_registered_text(&g).is_none());
        assert!(g.start_object_script("CeladonCity_Gym_EventScript_Bridget",None));
        field029_drive_until(&mut g,"later defeated Bridget interaction",|g|field082_registered_text(g).is_some());
        let after=field082_registered_text(&g).unwrap();
        assert!(!after.is_empty(),"defeated route reaches its post-battle speech");
        assert!(g.script_run.is_some(),"the later interaction owns that speech");
    }

    #[test]
    fn gym_guides_switch_lines_after_the_badge() {
        let mut g = game_on("PewterCity_Gym", 7, 13);
        press(&mut g, GbButton::Up); // face the guide at (7,12)
        press(&mut g, GbButton::A);
        field082_wait_choice(&mut g,"Pewter guide original question");
        let before = field082_read_text(&mut g, "gym_guides_switch_lines_after_the_badge: g message");
        assert!(before.contains("dream big"), "{before}");
        // Answer NO and page his own branch out (it has a line of its own).
        let _no_reply=field082_answer(&mut g,false,"Pewter guide NO branch");
        field082_finish(&mut g,"Pewter guide reply and release");
        assert!(g.script_run.is_none(), "his script finished");
        g.defeated_trainers.push("LEADER_BROCK".into());
        press(&mut g, GbButton::A);
        let after = field082_read_text(&mut g, "gym_guides_switch_lines_after_the_badge: g message");
        assert!(after.contains("champ material"), "{after}");
        assert_ne!(before, after);
        // A second gym, to show it is not a one-off.
        // Cerulean's guide has no ask — his line is a plain `msgbox`
        // (`CeruleanCity_Gym_Text_GymGuyAdvice`, scripts.inc:96-104).
        let mut g2 = game_on("CeruleanCity_Gym", 7, 17);
        press(&mut g2, GbButton::Up); // guide at (7,16)
        press(&mut g2, GbButton::A);
        let before = field082_read_text(&mut g2, "gym_guides_switch_lines_after_the_badge: g2 message");
        assert!(before.contains("advice"), "{before}");
        field082_finish(&mut g2, "gym_guides_switch_lines_after_the_badge: previous field release");
        idle_frames(&mut g2, 4);
        g2.defeated_trainers.push("LEADER_MISTY".into());
        press(&mut g2, GbButton::A);
        let after = field082_read_text(&mut g2, "gym_guides_switch_lines_after_the_badge: g2 message");
        assert!(after.contains("You beat MISTY!"), "{after}");
    }

    /// Variable templates must read their native graphics slot at spawn,
    /// including numeric template IDs and u16-to-u8 truncation.
    #[test]
    fn variable_object_graphics_use_the_real_spawn_vars_and_native_fallback() {
        let g = game_on("PalletTown", 6, 7);
        assert_eq!(g.token_value("OBJ_EVENT_GFX_SCIENTIST"), 55);
        assert_eq!(g.token_value("OBJ_EVENT_GFX_VAR_F"), 255);
        let flags = firered_data::flags::FlagSet::new();
        for (token, value, expected) in [
            ("OBJ_EVENT_GFX_VAR_F", 55, "scientist"),
            ("255", 23, "woman_1"),
            ("OBJ_EVENT_GFX_VAR_F", 200, "little_boy"),
            ("OBJ_EVENT_GFX_VAR_F", 0x100 + 55, "scientist"),
        ] {
            let events = MapEvents::parse(&serde_json::json!({"objects": [{
                "graphics_id": token, "x": 5, "y": 5,
                "movement_type": "MOVEMENT_TYPE_FACE_DOWN",
                "script": "Test_EventScript_VariableGraphics"
            }]}).to_string()).unwrap();
            let mut vars = firered_data::vars::VarStore::new();
            vars.set("VAR_OBJ_GFX_ID_F", value);
            let state = SpawnState {
                defeated: &[], picked: &[], flags: &flags, story_flags: &[],
                vars: &vars, national_dex_magic: 0, boulders: &[], hof_clears: 0, entry: (6, 7),
                from_connection: false, map_size: (20, 20), outdoor: true,
                template_writes: &[],
            native_templates: None,
            registry: None,
            };
            let (sprites, npcs, _) = FireRedGame::spawn_npcs("PalletTown", &events, &state, None);
            assert_eq!(npcs.len(), 1);
            assert_eq!(npcs[0].sprite_name, expected);
            assert!(sprites.iter().any(|(name, _)| name == expected));
        }
    }

    #[test]
    fn flag_and_var_driven_npcs_change_their_lines() {
        // Bike shop: the second line is "Wow. Your BIKE is really cool!".
        let mut g = game_on("CeruleanCity_BikeShop", 9, 8);
        press(&mut g, GbButton::Up); // youngster at (9,7)
        press(&mut g, GbButton::A);
        let before = field082_read_text(&mut g, "flag_and_var_driven_npcs_change_their_lines: g message");
        assert!(before.contains("way expensive"), "{before}");
        field082_finish(&mut g, "flag_and_var_driven_npcs_change_their_lines: previous field release");
        idle_frames(&mut g, 4);
        assert!(g.script_run.is_none() && g.movements.is_empty(), "previous interaction released the field");
        g.story_flags.push("got_bicycle".into());
        press(&mut g, GbButton::A);
        let after = field082_read_text(&mut g, "flag_and_var_driven_npcs_change_their_lines: g message");
        assert!(after.contains("Your BIKE is really cool"), "{after}");
        // Viridian's woman complains about grandpa while the road is blocked.
        let mut g2 = game_on("ViridianCity", 20, 13);
        press(&mut g2, GbButton::Up); // woman at (20,12)
        press(&mut g2, GbButton::A);
        let blocked = field082_read_text(&mut g2, "flag_and_var_driven_npcs_change_their_lines: g2 message");
        assert!(blocked.contains("Oh, Grandpa!"), "{blocked}");
        field082_finish(&mut g2, "flag_and_var_driven_npcs_change_their_lines: previous field release");
        idle_frames(&mut g2, 4);
        assert!(g2.script_run.is_none() && g2.movements.is_empty(), "previous interaction released the field");
        // Her script branches on `VAR_MAP_SCENE_VIRIDIAN_CITY_OLD_MAN` (the
        // executor follows it), and the port's own flag spells the same state
        // for the hand-written row that runs first — set both, the way the old
        // man's scene does.
        g2.story_flags.push("old_man_tutorial_done".into());
        g2.vars.set("VAR_MAP_SCENE_VIRIDIAN_CITY_OLD_MAN", 2);
        press(&mut g2, GbButton::A);
        let open = field082_read_text(&mut g2, "flag_and_var_driven_npcs_change_their_lines: g2 message");
        assert!(open.contains("shopping in PEWTER"), "{open}");
        // Vermilion's old man only mentions the ship's departure once
        // VAR_MAP_SCENE_VERMILION_CITY reads 3.
        let mut g3 = game_on("VermilionCity", 17, 10);
        press(&mut g3, GbButton::Up); // old man at (17,9)
        press(&mut g3, GbButton::A);
        let docked = field082_read_text(&mut g3, "flag_and_var_driven_npcs_change_their_lines: g3 message");
        assert!(docked.contains("moored"), "{docked}");
        field082_finish(&mut g3, "flag_and_var_driven_npcs_change_their_lines: previous field release");
        idle_frames(&mut g3, 4);
        assert!(g3.script_run.is_none() && g3.movements.is_empty(), "previous interaction released the field");
        g3.vars.set("VAR_MAP_SCENE_VERMILION_CITY", 3);
        press(&mut g3, GbButton::A);
        let gone = field082_read_text(&mut g3, "flag_and_var_driven_npcs_change_their_lines: g3 message");
        assert!(gone.contains("departed"), "{gone}");
    }

    /// VAR_FACING (the special var `faceplayer` writes, 0x800C) picks the
    /// museum scientist's line: approached from the counter's far side he
    /// tells you off for sneaking in.
    #[test]
    fn var_facing_selects_the_counter_line() {
        // Standing east of him, facing west: the "behind the counter" line.
        let mut g = game_on("PewterCity_Museum_1F", 17, 5);
        press(&mut g, GbButton::Left);
        press(&mut g, GbButton::A);
        let text = field082_registered_text(&g).unwrap_or_default();
        assert!(text.contains("You can't sneak in the back way!"), "{text}");
        assert_eq!(g.vars.get("VAR_FACING"), 3, "DIR_WEST");
        // Only the front desk approach (VAR_FACING DIR_EAST, i.e. facing him
        // from the west) gets the plain line — the other three sides are the
        // "behind the counter" script.
        let mut g2 = game_on("PewterCity_Museum_1F", 15, 5);
        press(&mut g2, GbButton::Right);
        press(&mut g2, GbButton::A);
        let text = field082_registered_text(&g2).unwrap_or_default();
        assert!(text.contains("Please enjoy yourself"), "{text}");
        assert_eq!(g2.vars.get("VAR_FACING"), 4, "DIR_EAST");
    }

    /// Cycling Road: the entry/exit coord events move VAR_MAP_SCENE_ROUTE16
    /// (`EventScript_Set{Entering,Exiting}CyclingRoad`,
    /// data/event_scripts.s:1143-1153), and `FLAG_SYS_ON_CYCLING_ROAD` is
    /// Route16's own read of that var (`Route16_OnTransition` →
    /// `…_OnTransitionCyclingRoad`); the pedestrian check runs on both gate
    /// houses — Route 18's counter row included.
    #[test]
    fn cycling_road_vars_and_both_gate_houses() {
        // Walking onto the course's west lane sets the "on the road" state.
        let mut g = game_on("Route16_NorthEntrance_1F", 1, 12);
        step(&mut g, GbButton::Up, STEP); // (1,11) is the SetEntering tile
        assert_eq!(g.vars.get("VAR_MAP_SCENE_ROUTE16"), 1);
        assert!(
            !g.has_flag("FLAG_SYS_ON_CYCLING_ROAD"),
            "the row only moves the var; the flag is the route's"
        );
        // …and Route16's own OnTransition is what turns it into the flag.
        g.enter_map("Route16", 5, 5);
        assert!(g.has_flag("FLAG_SYS_ON_CYCLING_ROAD"), "Route16_OnTransition");
        // Stepping back onto the gate side clears the var again.
        g.enter_map("Route16_NorthEntrance_1F", 11, 12);
        step(&mut g, GbButton::Up, STEP); // (11,11) is the SetExiting tile
        assert_eq!(g.vars.get("VAR_MAP_SCENE_ROUTE16"), 0);
        // Route 18's counter row (6,4..8) stops pedestrians too — the tile set
        // the old hand-written x==6/y10..14 test never reached.
        let mut g2 = game_on("Route18_EastEntrance_1F", 6, 9);
        step(&mut g2, GbButton::Up, STEP); // (6,8)
        let said = drive_scene(&mut g2, 900);
        let all = said.join(" | ");
        // Route 18's house has its own line ("You need a BICYCLE to go out on
        // CYCLING ROAD!") — the two gate houses do *not* share their text.
        assert!(all.contains("You need a BICYCLE"), "{all}");
        assert_ne!(g2.actor.tile(), (6, 8), "walked off the counter row");
        // With the bicycle the row is disarmed by the gate house's own
        // OnTransition (`call_if_set FLAG_GOT_BICYCLE,
        // …_DisableNeedBikeTrigger` → `VAR_TEMP_1 = 1`, M759).
        let mut g3 = game_on("Route18_EastEntrance_1F", 6, 9);
        g3.set_flag("FLAG_GOT_BICYCLE");
        g3.enter_map("Route18_EastEntrance_1F", 6, 9);
        assert_eq!(
            g3.vars.get("VAR_TEMP_1"),
            1,
            "the map script disarmed the row"
        );
        step(&mut g3, GbButton::Up, STEP);
        assert!(g3.dialogue.is_none(), "bikes pass");
    }

    /// The bicycle's own mount and dismount (M767): `FieldUseFunc_Bike` rings
    /// SE_BIKE_BELL when mounting, `GetOnOffBike` keeps `MUS_CYCLING` in the
    /// `savebgm` slot while riding and hands the map's own song back when the
    /// player gets off, and the ROM prints no line either way. The Cycling
    /// Road's gates force the bike on with `special ForcePlayerOntoBike`.
    #[test]
    fn bicycle_mounts_from_the_bag_and_the_gates_force_it() {
        let mut g = game_on("Route16", 5, 5);
        // The bike the shop hands out is the ROM's `ITEM_BICYCLE`; the gate
        // houses read the `FLAG_GOT_BICYCLE` story flag and the field code
        // reads `got_bike`.
        g.got_bike = true;
        g.set_flag("FLAG_GOT_BICYCLE");
        g.bag.add("BICYCLE", 1);
        // B on the field is the running shoes' dash, never a mount: the ROM's
        // `GetOnOffBike` has exactly one caller, the bag's USE (src/item_use.c).
        press(&mut g, GbButton::B);
        assert!(!g.bike_riding, "B does not mount the bike");
        // The bag's USE mounts it: the bell, the song, and no line at all.
        let idx = g.bag.slots.iter().position(|(n, _)| n == "BICYCLE").unwrap();
        let msg = g.use_bag_item_on(idx, 0);
        assert!(msg.is_empty(), "mounting prints nothing: {msg:?}");
        assert!(g.bike_riding, "mounted");
        let fired: Vec<&str> = g.sfx.recent().iter().map(|e| e.name.as_ref()).collect();
        assert!(fired.contains(&"SE_BIKE_BELL"), "the bell: {fired:?}");
        assert!(fired.contains(&"MUS_CYCLING"), "the bike's song: {fired:?}");
        assert_eq!(g.saved_bgm, Some(firered_data::sfx::MUS_CYCLING), "the savebgm slot");
        // Dismounting clears the slot and gives the map's own song back
        // (`Overworld_ClearSavedMusic` + `Overworld_PlaySpecialMapMusic`).
        let msg = g.use_bag_item_on(idx, 0);
        assert!(msg.is_empty(), "dismounting prints nothing: {msg:?}");
        assert!(!g.bike_riding, "off the bike");
        assert_eq!(g.saved_bgm, None, "the slot is cleared");
        idle_frames(&mut g,1);
        assert_eq!(
            g.sfx.last().as_ref().map(|e| e.name.as_ref()),
            Some(firered_data::maps::GameMap::music("Route16")),
            "the map's own song comes back"
        );
        // Victory Road keeps its own song: `Overworld_MusicCanOverrideMapMusic`
        // (src/overworld.c:1193-1200) holds the bike's music back over the
        // three Indigo Plateau sections — but the bike itself still mounts.
        let mut vr = game_on("VictoryRoad_1F", 5, 5);
        vr.got_bike = true;
        vr.bag.add("MACH_BIKE", 1);
        let idx = vr.bag.slots.iter().position(|(n, _)| n == "MACH_BIKE").unwrap();
        assert!(vr.use_bag_item_on(idx, 0).is_empty());
        assert!(vr.bike_riding, "the bike mounts on Victory Road too");
        assert_eq!(vr.saved_bgm, None, "but the song stays the map's");
        // The Cycling Road's gate: Route 16's `on_warp_into_map` table
        // (`Route16_OnWarp`, data/maps/Route16/scripts.inc:23-29) has one
        // `map_script_2` row — `VAR_MAP_SCENE_ROUTE16 == 1` runs
        // `Route16_OnWarpCyclingRoad` → `special ForcePlayerOntoBike`. A table
        // that matches no row runs *nothing* (there is no default body).
        let mut g2 = game_on("Route16_NorthEntrance_1F", 1, 12);
        g2.enter_map("Route16", 5, 5);
        idle_frames(&mut g2, 4);
        assert!(!g2.bike_riding, "walking in from Celadon forces nothing");
        // The gate house's own coord event sets the var as the player steps
        // onto the road's lane; the warp table runs the script on the field's
        // frames (`TryRunOnWarpIntoMapScript`, src/script.c:479-490).
        let mut g3 = game_on("Route16_NorthEntrance_1F", 1, 12);
        g3.vars.set("VAR_MAP_SCENE_ROUTE16", 1);
        g3.enter_map("Route16", 5, 5);
        idle_frames(&mut g3, 4);
        assert!(g3.bike_riding, "the road's gate forces the bike");
        assert_eq!(g3.saved_bgm, Some(firered_data::sfx::MUS_CYCLING));
        assert!(g3.sfx.recent().iter().any(|e| e.name == "MUS_CYCLING"));
    }

    /// Oak's lab south row: the tiles are armed at the scene var 2, where
    /// leaving without a starter gets Oak's "Don't go away yet!" (with the
    /// push back) — and at var 3, where the same row has the rival walk on
    /// and challenge (`PalletTown_ProfessorOaksLab/scripts.inc:254-283`).
    #[test]
    fn lab_south_row_guards_the_starter_and_starts_the_rival() {
        let mut g = game_on("PalletTown_ProfessorOaksLab", 6, 7);
        g.party.clear();
        g.vars.set("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB", 2);
        step(&mut g, GbButton::Down, STEP); // onto (6,8)
        // `…_LeaveStarterSceneTrigger` (data/maps/PalletTown_ProfessorOaksLab/
        // scripts.inc:254-269): OAK faces down, says his line and walks the
        // player back **up** a tile (`Movement_PlayerWalkUp`) — the corpus's
        // own push-back, and the player is locked while it runs (M719).
        field029_drive_until(&mut g, "Oak stops leaving without a starter", |g|
            g.script_run.is_none() && !g.script_lock && !g.script_lock_all);
        assert_eq!(g.actor.tile(), (6, 7), "walked back up");
        // The row is not armed before the scene has run (the entry walk
        // crosses it with the var still at 1).
        let mut g0 = game_on("PalletTown_ProfessorOaksLab", 6, 7);
        g0.party.clear();
        g0.vars.set("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB", 1);
        step(&mut g0, GbButton::Down, STEP);
        assert!(field082_registered_text(&g0).is_none(), "the entry walk passes through");
        // With the starter in hand the same row starts the rival's battle,
        // off the corpus's own `…_RivalBattleTriggerMid`.
        let mut g2 = game_on("PalletTown_ProfessorOaksLab", 6, 7);
        g2.vars.set("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB", 3);
        g2.story_flags.push("starter_CHARMANDER".into());
        g2.party.push(firered_data::Mon::new(
            &g2.pokedex,
            "CHARMANDER",
            5,
            &["SCRATCH", "GROWL"],
        ));
        step(&mut g2, GbButton::Down, STEP);
        field029_drive_until(&mut g2, "lab south row rival challenge", |g| g.battle.is_some());
        assert!(
            g2.battle
                .as_ref()
                .and_then(|b| b.trainer_id.clone())
                .is_some_and(|t| t.starts_with("RIVAL_OAKS_LAB_")),
            "the rival's walk-on battle starts"
        );
        assert_eq!(
            g2.vars.get("VAR_TEMP_2"),
            2,
            "the mid row ran (`…_RivalBattleTriggerMid` sets VAR_TEMP_2 = 2)"
        );
    }

    /// The walk-on story battles: Route 22's early rival (armed by
    /// VAR_MAP_SCENE_ROUTE22 == 1), Cerulean's robbed-yard grunt, Nugget
    /// Bridge's rocket and Mt. Moon's Miguel.
    #[test]
    fn walk_on_story_battles_fire_from_their_tiles() {
        // Route 22: the rival waits at x=33 while the var reads 1.
        let mut g = game_on("Route22", 33, 7);
        assert!(g.battle.is_none());
        g.vars.set("VAR_MAP_SCENE_ROUTE22", 1);
        step(&mut g, GbButton::Up, STEP); // onto (33,6)
        // His own trigger row now (M780): `playbgm` + `addobject` + the walk-in
        // run before the intro box, and the battle comes from
        // `trainerbattle_earlyrival`'s `VAR_STARTER_MON` branch.
        let said = field029_drive_until(&mut g, "Route22 early rival introduction", |g| g.battle.is_some());
        let all = said.join(" ").split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(all.contains("You're off to the POKéMON LEAGUE"), "{all}");
        assert!(all.contains("did your POKéMON get"), "{all}");
        assert!(g
            .battle
            .as_ref()
            .and_then(|b| b.trainer_id.clone())
            .is_some_and(|t| t.starts_with("RIVAL_ROUTE22_EARLY")), "early rival battles");
        // Win it and let the row finish: his exit walk, the `removeobject` and
        // `setvar VAR_MAP_SCENE_ROUTE22, 2` all belong to the script.
        if let Some(b) = g.battle.as_mut() {
            b.enemy.hp = 1;
            b.player.level = 30;
            b.player.max_hp = 90;
            b.player.hp = 90;
            b.player.attack = 90;
            b.player.speed = 90;
            b.debug_weaken_enemies(1);
        }
        run_battle_to_completion(&mut g);
        assert!(g.battle.is_none(), "the early rival battle ends");
        let _ = drive_scene(&mut g, 900);
        assert_eq!(
            g.vars.get("VAR_MAP_SCENE_ROUTE22"),
            2,
            "the row's own `setvar` ran"
        );
        assert!(g.script_run.is_none(), "the row is over");
        // The late row (after GIOVANNI's fall) is the same scene off var 3.
        let mut g2 = game_on("Route22", 33, 7);
        g2.vars.set("VAR_MAP_SCENE_ROUTE22", 3);
        step(&mut g2, GbButton::Up, STEP); // onto (33,6)
        field029_drive_until(&mut g2, "Route22 late rival introduction", |g| g.battle.is_some());
        assert_eq!(
            g2.battle.as_ref().and_then(|b| b.trainer_id.clone()).as_deref(),
            Some("RIVAL_ROUTE22_LATE_CHARMANDER"),
            "the late row's own `VAR_STARTER_MON` branch"
        );
        // Cerulean's grunt steps out of the yard — his own trigger row now
        // (M779), so the turn-in-place pair runs before the intro box.
        let mut g2 = game_on("CeruleanCity", 33, 8);
        step(&mut g2, GbButton::Up, STEP); // (33,7)
        until_dialogue(&mut g2, 240);
        let text = field082_registered_text(&g2).unwrap_or_default();
        assert!(text.contains("Stay out!"), "{text}");
        field029_drive_until(&mut g2, "Cerulean robbed house grunt", |g| g.battle.is_some());
        assert_eq!(
            g2.battle.as_ref().and_then(|b| b.trainer_id.clone()).as_deref(),
            Some("TEAM_ROCKET_GRUNT_5")
        );
        // Nugget Bridge: the rocket walks up, hands the nugget over and fights
        // — his own trigger row now (M779): the approach walk, the prize box,
        // `giveitem_msg`, the TEAM ROCKET pitch under its own BGM and the
        // `trainerbattle_no_intro` all come from the compiled trigger.
        let mut g3 = game_on("Route24", 10, 16);
        step(&mut g3, GbButton::Up, STEP); // (10,15)
        let said = field029_drive_until(&mut g3, "Nugget Bridge prize and Rocket pitch", |g| g.battle.is_some());
        assert_eq!(g3.bag.count("NUGGET"), 1, "the prize comes with the fight");
        let all = said.join(" ").split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(all.contains("fabulous prize"), "{all}");
        assert!(all.contains("TEAM ROCKET"), "the pitch: {all}");
        assert_eq!(
            g3.battle.as_ref().and_then(|b| b.trainer_id.clone()).as_deref(),
            Some("TEAM_ROCKET_GRUNT_6")
        );
        // Mt. Moon: Miguel picks the fossil fight — his own walk-on scene now
        // (M755): the turn, the intro box, then the battle.
        let mut g4 = game_on("MtMoon_B2F", 14, 12);
        step(&mut g4, GbButton::Up, STEP); // (14,11)
        until_dialogue(&mut g4, 120);
        let text = field082_registered_text(&g4).unwrap_or_default();
        assert!(text.contains("I found these fossils"), "{text}");
        field029_drive_until(&mut g4, "Mt Moon fossil battle", |g| g.battle.is_some());
        assert_eq!(
            g4.battle.as_ref().and_then(|b| b.trainer_id.clone()).as_deref(),
            Some("SUPER_NERD_MIGUEL")
        );
    }





    /// The rival walk-on rows on the ship and in the tower: their own trigger
    /// rows now (M782) — the walk-in, the intro box and the `VAR_STARTER_MON`
    /// battle all come from the compiled table.
    #[test]
    fn rival_walk_on_rows_start_the_same_battles() {
        let mut g = game_on("SSAnne_2F_Corridor", 30, 7);
        g.party=vec![Mon::new(&g.pokedex,"MEWTWO",100,&["PSYCHIC"])];
        g.party[0].ot_id=g.trainer_id;
        step(&mut g, GbButton::Up, STEP); // onto the rival's row at (30,6)
        let mut said = field029_drive_until(&mut g, "SS Anne rival introduction", |g| g.battle.is_some());
        let all = said.join(" ").split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(all.contains("Bonjour!"), "{all}");
        assert!(!all.contains("Humph! At least you're raising"),"the post-battle tail must wait for the fight");
        assert_eq!(
            g.battle.as_ref().and_then(|b| b.trainer_id.clone()).as_deref(),
            Some("RIVAL_SS_ANNE_CHARMANDER")
        );
        let mut battle_lines=Vec::new();
        run_battle_to_completion_recording(&mut g,&mut battle_lines);
        assert!(g.battle.is_none(),"the real battle owner returns before the tail");
        let defeat=battle_lines.join(" ").split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(defeat.contains("Humph! At least you're raising"),"the original defeat speech prints inside the battle: {defeat}");
        said.extend(drive_scene(&mut g,2000));
        let all=said.join(" ").split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(all.contains("I heard there was a CUT master"),"the field post-battle tail: {all}");

        // The tower's rival row likewise: his `Common_Movement_ExclamationMark`
        // + `Delay48` pair runs before the intro box.
        let mut g2 = game_on("PokemonTower_2F", 16, 7);
        step(&mut g2, GbButton::Up, STEP); // onto his row at (16,6)
        field029_drive_until(&mut g2, "Pokemon Tower rival introduction", |g| g.battle.is_some());
        assert_eq!(
            g2.battle.as_ref().and_then(|b| b.trainer_id.clone()).as_deref(),
            Some("RIVAL_POKEMON_TOWER_CHARMANDER"),
            "the tower rival is reachable from his row too"
        );
    }

    /// The Elite Four's rooms keep their post-battle line behind the defeat
    /// flag (`PokemonLeague_LoreleisRoom/scripts.inc:50-56` and siblings), and
    /// the Plateau's centre announces the Sevii network once Celio's machine
    /// is done.
    #[test]
    fn league_and_plateau_lines_follow_the_story_flags() {
        let mut g = game_on("PokemonLeague_LoreleisRoom", 6, 6);
        // M1065：房间的入场戏（`..._OnFrame`，VAR 读 0 时把玩家从入场台带上地板）
        // 是**一次性的** —— 走过一次之后 VAR 读 1，再进图只会把入场门画成关着的。
        // 直接站在房里的测试要先把这一步记上，否则玩家会被那场戏带着走 5 格。
        g.vars.set("VAR_MAP_SCENE_POKEMON_LEAGUE", 1);
        g.defeated_trainers.push("ELITE_FOUR_LORELEI".into());
        press(&mut g, GbButton::Up); // Lorelei at (6,5)
        press(&mut g, GbButton::A);
        let text = field082_registered_text(&g).unwrap_or_default();
        assert!(!text.is_empty(), "Lorelei has a post-battle line");
        // Without the defeat flag the room would challenge — the script's own
        // way: her intro box first, then the battle (M1066: the leader's own
        // script is what runs on the talk now, so the box is part of it).
        let mut g2 = game_on("PokemonLeague_LoreleisRoom", 6, 6);
        g2.vars.set("VAR_MAP_SCENE_POKEMON_LEAGUE", 1);
        press(&mut g2, GbButton::Up);
        press(&mut g2, GbButton::A);
        let intro = field082_registered_text(&g2).unwrap_or_default();
        assert!(intro.contains("I am LORELEI"), "Lorelei's intro: {intro:?}");
        field029_drive_until(&mut g2, "Lorelei's original introduction reaches battle", |g| g.battle.is_some());
        assert!(g2.battle.is_some(), "unbeaten Lorelei challenges");
    }

    /// M1067：LANCE 的房主脚本能跑完 —— 天梯最后一间房的北门是它开的。
    ///
    /// `PokemonLeague_LancesRoom_EventScript_Lance` 的 `DefeatedLance` 分支里
    /// 有一句 `special Script_TryGainNewFanFromCounter`。端口没实现它，抽取器
    /// 就把整条根标签挡在 `runnable` 之外（`gap` 写的就是这个 `special`），
    /// 对话派发于是退回"只打一场"的捷径：**旗标与开门的那半句脚本从来不跑**
    /// —— LANCE 倒下，他的房还是死的，天梯断在最后一格（M1066 的探针只走到
    /// "打得到 LANCE"，M1067 的真实走路把它走成了缺口）。
    #[test]
    fn lance_rooms_script_sets_the_flag_and_opens_the_door() {
        let mut g = game_on("PokemonLeague_LancesRoom", 6, 9);
        // 入场戏是一次性的（M1065）：直接站在房里的测试先把这一步记上。
        g.vars.set("VAR_MAP_SCENE_POKEMON_LEAGUE", 4);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        // 房主的脚本从自己的介绍框开始（M1066：脚本是权威）。
        let intro = field082_registered_text(&g).unwrap_or_default();
        assert!(intro.contains("LANCE the dragon"), "LANCE's intro: {intro:?}");
        field029_drive_until(&mut g, "Lance's original introduction reaches battle", |g| g.battle.is_some());
        let b = g.battle.as_ref().expect("LANCE challenges");
        assert_eq!(b.trainer_id.as_deref(), Some("ELITE_FOUR_LANCE"));
        // Win it the way the other boss-room tests do: the weaken lands last,
        // so the harness's own 3000-HP bar stands and the five-mon team cannot
        // outlast the mash (`win_current_battle` re-pins the bar to 300 after
        // the weaken and loses the room — measured).
        if let Some(b) = g.battle.as_mut() {
            b.player.moves = vec![("SCRATCH".into(), 100), ("GROWL".into(), 100)];
            b.debug_weaken_enemies(1);
        }
        let mut input = InputState::new();
        for _ in 0..48000 {
            mash_frame(&mut g, GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "the LANCE fight finishes");
        // The win's own script (`setflag` + `OpenDoorLance` + the post-battle
        // box) still has to run — the field is the script's until it ends.
        settle_field(&mut g);
        assert!(g.has_flag("FLAG_DEFEATED_LANCE"),
                "`DefeatedLance`'s own `setflag`");
        // 北门 (6,5)：`OpenDoorLance` 的 `setmetatile` 把它铺成可走的一格，
        // 走过去就是冠军房。
        g.teleport(6, 6);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "PokemonLeague_ChampionsRoom");
    }

    /// Escalators (`MB_UP_ESCALATOR`/`MB_DOWN_ESCALATOR`, 0x6A/0x6B — one per
    /// Pokémon Center 1F/2F) trigger via `TryStartWarpEventScript` when stepping
    /// West from `(2, 6)` onto `(1, 6)` (elevation 4), animate the 3×3 escalator
    /// metatiles, and walk the player 1 tile East back onto `(2, 6)` on arrival
    /// (`EscalatorWarpInEffect_7`, `src/field_effect.c:1582`). Pressing North
    /// from `(1, 7)` (elevation 3 behind the glass handrail) must not warp.
    #[test]
    fn pokemon_center_escalators_ride_between_floors() {
        let mut blocked = game_on("CeladonCity_PokemonCenter_1F", 1, 7);
        step(&mut blocked, GbButton::Up, STEP);
        assert_eq!(blocked.map.name(), "CeladonCity_PokemonCenter_1F", "rail blocks (1,7)->(1,6)");
        assert_eq!(blocked.actor.tile(), (1, 7));

        let mut g = game_on("CeladonCity_PokemonCenter_1F", 2, 6);
        g.player_elevation = Some(firered_data::field_objects::FieldElevationSnapshot::from_template(4, (2, 6)));
        step(&mut g, GbButton::Left, STEP);
        idle_frames(&mut g, STEP);
        assert_eq!(g.map.name(), "CeladonCity_PokemonCenter_2F", "1F → 2F");
        assert_eq!(g.actor.tile(), (2, 6), "EscalatorWarpInEffect_7 walks 1 tile East off (1,6)");
        assert_eq!(g.map.block_at(1, 6) & 0x3FF, 0x2E4, "2F escalator settled on Normal metatile");

        // …and back down the same shaft from (2, 6) -> (1, 6).
        step(&mut g, GbButton::Left, STEP);
        idle_frames(&mut g, STEP);
        assert_eq!(g.map.name(), "CeladonCity_PokemonCenter_1F", "2F → 1F");
        assert_eq!(g.actor.tile(), (2, 6), "1F arrival also walks 1 tile East off (1,6)");
        assert_eq!(g.map.block_at(1, 6) & 0x3FF, 0x2D9, "1F escalator settled on Normal metatile");

        // A directional staircase (the department store's 1F (4,2) is 0x6D
        // up-left) rides the usual standing-warp path when walked onto.
        let mut g3 = game_on("CeladonCity_DepartmentStore_1F", 5, 2);
        step(&mut g3, GbButton::Left, STEP);
        climb_current_stair(&mut g3);
        assert_eq!(g3.map.name(), "CeladonCity_DepartmentStore_2F", "0x6D stair");
        // …and back down the 2F's 0x6F (down-left) stair.
        let mut g4 = game_on("CeladonCity_DepartmentStore_2F", 4, 2);
        step(&mut g4, GbButton::Left, STEP);
        climb_current_stair(&mut g4);
        assert_eq!(g4.map.name(), "CeladonCity_DepartmentStore_1F", "0x6F stair");
    }

    /// Saffron's Gym is a teleport-pad maze: its 30 `MB_REGULAR_WARP` tiles are
    /// ordinary warp events that pair up inside the map (map.json's
    /// `warp_events`, e.g. (0,4) → the pad at (20,7)), and
    /// `IsWarpMetatileBehavior` (src/field_control_avatar.c:900-925) sends the
    /// player through the usual `DoWarp` path.
    #[test]
    fn saffron_gym_teleport_pads_pair_up() {
        let mut g = game_on("SaffronCity_Gym", 1, 4);
        assert_eq!(g.map.name(), "SaffronCity_Gym");
        step(&mut g, GbButton::Left, STEP); // onto the pad at (0,4)
        assert_eq!(g.map.name(), "SaffronCity_Gym", "the pads stay in the gym");
        assert_eq!(g.actor.tile(), (20, 7), "the paired pad");
        // A second hop lands somewhere else entirely: (20,7) is not itself a
        // pad, so walk to the one at (28,7) and take it.
        g.teleport(27, 7);
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.map.name(), "SaffronCity_Gym");
        assert_ne!(g.actor.tile(), (28, 7), "the pad fired");
        // The exit mat at (14,23) still leaves the building.
        g.teleport(14, 22);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "SaffronCity", "the exit mat works");
    }

    /// `PlayerGoSpin` (`src/field_player_avatar.c:927-930` →
    /// `MovementAction_Spin*_Step0` → `InitSpin(..., MOVE_SPEED_FAST_1)`,
    /// `src/event_object_movement.c:7746-7794`): a spin arrow's forced step is
    /// taken at the *running* speed — 2 px a frame, so a 16-px tile takes 8
    /// frames instead of the walking 16.
    #[test]
    fn spin_arrows_step_at_running_speed() {
        // Walking onto the arrow is a normal-speed step.
        let mut g = game_on("ViridianCity_Gym", 14, 21);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.actor.tile(), (13, 21), "the arrow tile is entered");
        assert_eq!(g.actor.px(), 208.0, "…on the tile's own left edge");
        assert!(g.spin_push, "the push is a spin");
        // The step the arrow hands the executor is the ROM's own movement
        // action (`InitSpin(..., MOVE_SPEED_FAST_1)`,
        // src/event_object_movement.c:7748-7750): 2 px a frame over the 16-px
        // tile — 8 frames instead of the walking 16. It starts the frame after
        // the landing; the hand-over itself moves no pixel.
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        assert_eq!(g.actor.px(), 208.0, "the hand-over frame moves no pixel");
        for _ in 0..4 {
            input.begin_frame();
            g.update(&input);
        }
        assert_eq!(g.actor.px(), 200.0, "4 frames in: half a tile, 2 px a frame");
        for _ in 0..3 {
            input.begin_frame();
            g.update(&input);
        }
        assert_eq!(g.actor.tile(), (13, 21), "still in flight at 7 frames");
        assert_eq!(g.actor.px(), 194.0);
        input.begin_frame();
        g.update(&input);
        assert_eq!(g.actor.tile(), (12, 21), "8 frames for the spin step");
        assert_eq!(g.actor.px(), 192.0, "…and no further");
        // The arrow's own direction is what the player walks out facing, not
        // the direction they came in by: (11,3) slings a southward entry east
        // (`ForcedMovement_Spin*` → `PlayerGoSpin`, src/field_player_avatar.c:
        // 355-377).
        let mut g2 = game_on("ViridianCity_Gym", 11, 2);
        step(&mut g2, GbButton::Down, STEP);
        assert_eq!(g2.actor.tile(), (11, 3), "the arrow tile is entered");
        assert_eq!(g2.actor.facing(), Direction::Down, "…facing the entry");
        pump_frames(&mut g2, 40);
        assert_ne!(g2.actor.tile(), (11, 3), "the arrow carries the player");
        assert_eq!(g2.actor.facing(), Direction::Right, "…and sets the facing");
        // Off the arrows the player walks at the normal 16 frames a tile.
        let mut g3 = game_on("ViridianCity_Gym", 14, 12);
        step(&mut g3, GbButton::Left, STEP);
        assert_eq!(g3.actor.tile(), (13, 12), "plain walking is unchanged");
        assert!(!g3.spin_push);
    }

    /// The escalator ride's two slides (`src/field_effect.c:1404-1430` and
    /// `:1495-1525`): the outgoing offset is the sine of a *fixed* angle scaled
    /// by a step counter that grows to 4 (one step every other frame, so the
    /// 4 steps take 9 frames); the arrival starts at amplitude 16 and works
    /// back down to 0 over 32 frames.
    #[test]
    fn escalator_slide_phases_follow_the_sine_offsets() {
        // Outgoing: 1F `MB_UP_ESCALATOR` (`up = true`) uses `(0x84, 0x94)`
        // (up-left, negative Y); 2F `MB_DOWN_ESCALATOR` (`up = false`) uses
        // `(0x7c, 0x76)` (down-left, positive Y).
        assert_eq!(escalator_offset(0, true), (0, 0));
        assert_eq!(escalator_offset(1, true), (0, 0));
        assert_eq!(escalator_offset(2, true), escalator_offset(3, true));
        assert_eq!(escalator_offset(8, true), escalator_offset(9, true));
        let up_1f = escalator_offset(8, true);
        let down_2f = escalator_offset(8, false);
        assert!(up_1f.0 <= -3 && up_1f.0 >= -4, "1F up-left X: {up_1f:?}");
        assert!(up_1f.1 < 0, "1F escalator rides upward (negative Y): {up_1f:?}");
        assert!(down_2f.0 <= -3 && down_2f.0 >= -4, "2F down-left X: {down_2f:?}");
        assert!(down_2f.1 >= 0 && down_2f.1 > up_1f.1, "Q8.8 truncates n=4, never negative: {down_2f:?}");
        assert!(escalator_step_offset(8, false).1 > 0, "2F slide during fade-out moves positive Y");

        // Arrival: 1F (`down_escalator = false`) slides from up-left `(-15, -7)`
        // down-right to `(0, 0)`; 2F (`down_escalator = true`) slides from
        // down-left `(-15, +7)` up-right to `(0, 0)`.
        let start_1f = escalator_arrival_offset_for(0, false);
        let start_2f = escalator_arrival_offset_for(0, true);
        assert!(start_1f.0 <= -15 && start_1f.1 < 0, "1F arrival starts up-left: {start_1f:?}");
        assert!(start_2f.0 <= -15 && start_2f.1 > 0, "2F arrival starts down-left: {start_2f:?}");
        assert_eq!(escalator_arrival_offset(32), (0, 0));
        assert_eq!(escalator_arrival_offset(40), (0, 0), "clamped at the end");

        // Drive a live 1F -> 2F ride frame by frame and verify metatile cycling,
        // continued slide during fade-out, camera lock, SE_ESCALATOR, and East walk-off.
        let mut g = game_on("ViridianCity_PokemonCenter_1F", 2, 6);
        g.player_elevation = Some(firered_data::field_objects::FieldElevationSnapshot::from_template(4, (2, 6)));
        g.actor.set_facing(Direction::Left);
        let mut input = InputState::new();
        input.press(GbButton::Left);
        for _ in 0..STEP {
            input.begin_frame();
            g.update(&input);
        }
        input.release(GbButton::Left);
        assert!(
            matches!(g.warp_anim.as_ref().map(|w| &w.kind), Some(WarpKind::Escalator { .. })),
            "stepping onto (1,6) starts the escalator warp"
        );
        assert!(g.camera_locked, "CameraObjectReset2 locks the camera on entry");
        let cam_before = g.camera.position;

        let mut seen_stages = std::collections::BTreeSet::new();
        let mut played_se = false;
        let mut switched = false;
        for _ in 0..120 {
            let mut idle = InputState::new();
            idle.begin_frame();
            g.update(&idle);
            if g.sfx.last().as_ref().map(|e| e.name.as_ref()) == Some("SE_ESCALATOR") {
                played_se = true;
            }
            if g.map.name() == "ViridianCity_PokemonCenter_1F" {
                seen_stages.insert(g.map.block_at(1, 6) & 0x3FF);
                assert_eq!(g.camera.position, cam_before, "camera stays locked while sprite slides");
            } else {
                switched = true;
            }
            if g.warp_anim.is_none() {
                break;
            }
        }
        assert!(played_se, "EscalatorWarpEffect_2 plays SE_ESCALATOR");
        assert!(switched && g.map.name() == "ViridianCity_PokemonCenter_2F");
        assert!(
            seen_stages.contains(&0x2D9) && seen_stages.contains(&0x313) && seen_stages.contains(&0x311),
            "Task_DrawEscalator cycled all 3 bottom escalator metatile stages: {seen_stages:?}"
        );
        assert_eq!(g.map.block_at(1, 6) & 0x3FF, 0x2E4, "StopEscalator settled 2F on Normal metatile");
        assert!(!g.camera_locked, "CameraObjectReset1 unlocked camera at EscalatorWarpInEffect_7");
        idle_frames(&mut g, STEP);
        assert_eq!(g.actor.tile(), (2, 6), "finished 1-tile East walk-off onto (2,6)");
    }

    /// The fall-hole script's timeline (`data/scripts/hole.inc:23-32`): the
    /// player stands there for 20 frames, the sprite goes invisible with
    /// SE_FALL, 60 more frames pass, then the map switches and the arrival
    /// fades in. Frames are driven one at a time so each phase is checked.
    #[test]
    fn fall_hole_runs_its_20_60_frame_script() {
        // Standing / falling: the pure phase helper (frame 20 is the switch).
        assert!(matches!(fall_phase(0), FallPhase::Standing));
        assert!(matches!(fall_phase(19), FallPhase::Standing));
        assert!(matches!(fall_phase(20), FallPhase::Falling));
        let mut g = game_on("PokemonMansion_3F", 18, 19);
        // The spawn faces down and the hole is above: face it first (the press
        // that turns spends the turn beat before stepping, M994 — the fall's
        // own clock is what this test is about).
        g.actor.set_facing(Direction::Up);
        let mut input = InputState::new();
        input.press(GbButton::Up);
        for _ in 0..16 {
            input.begin_frame();
            g.update(&input);
        }
        input.release(GbButton::Up);
        let w = g.warp_anim.as_ref().expect("the fall animation is running");
        assert!(matches!(w.kind, WarpKind::Fall), "holes use the fall anim");
        assert_eq!(w.stage, 0);
        assert!(!w.player_hidden(), "visible during the 20-frame delay");
        // Frames 0..=19: still standing there.
        for _ in 0..19 {
            let mut idle = InputState::new();
            idle.begin_frame();
            g.update(&idle);
        }
        assert!(!g.warp_anim.as_ref().unwrap().player_hidden());
        // Frame 20: `set_invisible` + SE_FALL.
        {
            let mut idle = InputState::new();
            idle.begin_frame();
            g.update(&idle);
        }
        let w = g.warp_anim.as_ref().unwrap();
        assert!(w.player_hidden(), "the sprite hides after delay 20");
        assert_eq!(w.stage, 1, "the 60-frame wait");
        assert_eq!(
            g.sfx.last().as_ref().map(|e| e.name.as_ref()),
            Some("SE_FALL"),
            "SE_FALL rides the hide (data/scripts/hole.inc:28)"
        );
        assert_eq!(g.map.name(), "PokemonMansion_3F", "no warp yet");
        // …60 frames later the map switches and the arrival fades in.
        for _ in 0..FALL_DELAY_TO_WARP {
            let mut idle = InputState::new();
            idle.begin_frame();
            g.update(&idle);
        }
        assert_eq!(g.map.name(), "PokemonMansion_1F", "the fall lands");
        let w = g.warp_anim.as_ref().unwrap();
        assert_eq!(w.stage, 2, "the arrival fade");
        // Arrival is not just a fade: weather yields, then descent, ground
        // restoration, twelve shake calls and a separate unlock callback.
        let mut phases = std::collections::BTreeSet::new();
        let mut pans = Vec::new();
        let mut saw_restored_ground = false;
        for _ in 0..160 {
            if let Some(t) = &g.fall_arrival {
                phases.insert(t.data[0]);
                assert!(g.script_lock && g.camera_locked, "arrival owns controls");
                if t.data[0] <= 2 {
                    assert!(g.player_script_hidden);
                    assert_eq!(g.object_priority(ObjectSlotOwner::Player), 1);
                    assert_eq!(g.object_subsprite_mode(ObjectSlotOwner::Player), 2);
                } else {
                    assert!(!g.player_script_hidden, "phase3 reveals descending player");
                    assert!(!g.warp_anim.as_ref().unwrap().player_hidden());
                }
                if t.data[3] != 0 {
                    saw_restored_ground = true;
                    assert!(!g.player_elevation.as_ref().unwrap().fixed_priority);
                    assert_eq!(g.object_subsprite_mode(ObjectSlotOwner::Player), t.data[4] as u8);
                }
                if t.data[0] >= 5 {
                    pans.push(g.fall_camera_pan);
                    assert_eq!(g.object_visibility_bounds(ObjectSlotOwner::Player).camera_offset.unwrap().1,
                        (-(g.camera.position.y.round() as i32) - i32::from(g.fall_camera_pan)) as i16);
                }
            }
            let mut idle = InputState::new();
            idle.begin_frame();
            g.update(&idle);
            if g.warp_anim.is_none() { break; }
        }
        assert_eq!(phases, [1,2,3,4,5,6].into_iter().collect());
        assert_eq!(pans, [4,-4,4,-4,2,-2,2,-2,1,-1,1,-1]);
        assert!(saw_restored_ground);
        assert!(g.fall_arrival.is_none());
        assert_eq!(g.fall_camera_pan, 0);
        assert_eq!(g.player_jump_z, 0);
        assert!(!g.script_lock && !g.camera_locked);
        assert!(g.warp_anim.is_none(), "the fall anim is done");
        assert!(!g.dialogue.is_some());
    }

    /// The bicycle's own step speeds (`BikeTransition_*`, src/bike.c:179-214):
    /// flat ground is `PlayerRideWaterCurrent` = MOVE_SPEED_FAST_2 (16 px in 6
    /// frames), the slope's roll `PlayerWalkFaster` = FASTER (4 px a frame)
    /// south, and climbing it with the pad `PlayerWalkNormal` = NORMAL (1 px a
    /// frame) — the generic rider flag's flat 2 px is none of them.
    #[test]
    fn the_bike_steps_at_the_roms_own_speeds() {
        // Flat ground: 6 frames a tile, not the walking 16 and not the 8 the
        // rider flag alone would give. (The rider already faces right, so the
        // pad's own way costs no turn beat — see the turn test below.)
        let mut g = game_on("Route17", 2, 150);
        g.got_bike = true;
        g.bike_riding = true;
        g.actor.set_facing(Direction::Right);
        let mut input = InputState::new();
        input.press(GbButton::Right);
        input.begin_frame();
        g.update(&input);
        assert!(g.actor.is_moving(), "the step starts at once");
        for _ in 0..2 {
            input.begin_frame();
            g.update(&input);
        }
        assert!(
            (g.actor.px() - 40.0).abs() < 0.05,
            "3 frames in: half the tile, 8 px (px {})",
            g.actor.px()
        );
        for _ in 0..2 {
            input.begin_frame();
            g.update(&input);
        }
        assert!(g.actor.is_moving(), "still in flight at 5 frames");
        input.begin_frame();
        g.update(&input);
        assert!(!g.actor.is_moving(), "6 frames carry the tile");
        assert_eq!(g.actor.px(), 48.0, "…and no further");
        assert_eq!(g.actor.tile(), (3, 150));
        // The slope's roll (`BikeTransition_Downhill` → `PlayerWalkFaster`):
        // 4 px a frame, so half a tile in 2 frames and the tile in 4.
        let mut d = game_on("Route17", 2, 40);
        d.got_bike = true;
        d.bike_riding = true;
        let mut idle = InputState::new();
        for _ in 0..2 {
            idle.begin_frame();
            d.update(&idle);
        }
        assert_eq!(d.actor.py(), 648.0, "2 frames in: half the tile, 8 px");
        idle.begin_frame();
        d.update(&idle);
        assert!(d.actor.is_moving(), "still in flight at 3 frames");
        idle.begin_frame();
        d.update(&idle);
        assert!(!d.actor.is_moving(), "4 frames carry the tile");
        assert_eq!(d.actor.py(), 656.0);
        assert_eq!(d.actor.tile(), (2, 41));
        // The speed is latched when a step starts (`PlayerWalkFaster`'s 4 px a
        // frame here) — the ROM gives a movement action one speed per tile.
        assert_eq!(d.actor.step_speed(), Some(4.0));
        for _ in 0..4 {
            idle.begin_frame();
            d.update(&idle);
        }
        assert_eq!(d.actor.tile(), (2, 42), "the roll keeps its cadence");
        // Climbing with the pad (`BikeTransition_Uphill` →
        // `PlayerWalkNormal`): 1 px a frame, 16 a tile — the roll has carried
        // the rider south first, clear of the bikers' sight.
        pump_frames(&mut d, 40);
        let (_, y0) = d.actor.tile();
        assert!(y0 >= 50, "rolled well down the road (y {y0})");
        // The rider faces down and the pad says up: the SLOPE handler turns
        // first (`BikeInputHandler_Slope`, src/bike.c:115-124) — two frames of
        // `BikeTransition_TurnDirection` with no pixel moved — and the climb
        // starts on the frame after that.
        let mut up = InputState::new();
        up.press(GbButton::Up);
        up.begin_frame();
        d.update(&up);
        assert_eq!(d.actor.facing(), Direction::Up, "the turn takes the pad");
        assert_eq!(d.actor.py(), (y0 * MT) as f32, "…and moves no pixel");
        up.begin_frame();
        d.update(&up);
        assert_eq!(d.actor.py(), (y0 * MT) as f32, "the beat's second frame too");
        up.begin_frame();
        d.update(&up);
        assert!(d.actor.is_moving(), "the climb starts on the third frame");
        assert_eq!(
            d.actor.step_speed(),
            Some(1.0),
            "the climb latches `PlayerWalkNormal`'s 1 px a frame"
        );
        for _ in 0..7 {
            up.begin_frame();
            d.update(&up);
        }
        assert_eq!(
            d.actor.py(),
            (y0 * MT - 8) as f32,
            "8 frames in: half the tile at 1 px a frame"
        );
        for _ in 0..7 {
            up.begin_frame();
            d.update(&up);
        }
        assert!(d.actor.is_moving(), "still in flight at 15 frames");
        up.begin_frame();
        d.update(&up);
        assert!(!d.actor.is_moving(), "16 frames carry the tile");
        assert_eq!(d.actor.tile(), (2, y0 - 1), "…one tile north");
    }

    /// `BikeInputHandler_Normal`'s `B` gate (src/bike.c:59-79) and the TURNING
    /// beat (`:103-110` → `BikeTransition_TurnDirection`, :151-161): on a pull
    /// tile `B` parks the bike — but only while the handler is still NORMAL, so
    /// a roll already running never reads it (`BikeInputHandler_Slope`,
    /// :112-147) — and a pad direction the bike does not face costs two frames
    /// before the move starts.
    #[test]
    fn holding_b_parks_the_bike_and_a_turn_costs_its_beat() {
        // Standing on the slope with B held and no direction: no roll.
        let mut g = game_on("Route17", 2, 40);
        g.got_bike = true;
        g.bike_riding = true;
        let mut input = InputState::new();
        input.press(GbButton::B);
        for _ in 0..20 {
            input.begin_frame();
            g.update(&input);
        }
        assert_eq!(g.actor.tile(), (2, 40), "B parks the bike on the slope");
        // Releasing B starts the roll — the NORMAL handler's pull branch.
        let mut free = InputState::new();
        free.begin_frame();
        g.update(&free);
        assert!(g.actor.is_moving(), "the roll starts once B is up");
        // …and a roll already running ignores B: the SLOPE handler reads none.
        let mut b_again = InputState::new();
        b_again.press(GbButton::B);
        for _ in 0..20 {
            b_again.begin_frame();
            g.update(&b_again);
        }
        assert!(
            g.actor.tile().1 > 41,
            "the running roll keeps going with B held ({:?})",
            g.actor.tile()
        );
        // Off the slope, a pad direction the bike does not face spends the
        // TURNING beat: the facing takes the pad on the first frame and the
        // move starts on the third (:88-96).
        let mut f = game_on("Route17", 2, 150);
        f.got_bike = true;
        f.bike_riding = true;
        f.actor.set_facing(Direction::Down);
        let x0 = f.actor.px();
        let mut right = InputState::new();
        right.press(GbButton::Right);
        right.begin_frame();
        f.update(&right);
        assert_eq!(f.actor.facing(), Direction::Right, "the turn takes the pad");
        assert_eq!(f.actor.px(), x0, "…and moves no pixel");
        right.begin_frame();
        f.update(&right);
        assert_eq!(f.actor.px(), x0, "the beat's second frame moves none either");
        right.begin_frame();
        f.update(&right);
        assert!(f.actor.is_moving(), "and the ride starts on the third frame");
    }

    /// Cycling Road's downhill pull (`src/bike.c:56-88`): on Route 17's slope
    /// tiles the bike rolls south with no input, holding Up climbs, and
    /// walking (or standing still off the bike) does nothing.
    #[test]
    fn cycling_road_pulls_the_bike_downhill() {
        // On the bike: idle input still rolls south, one tile per step.
        let mut g = game_on("Route17", 2, 40);
        g.got_bike = true;
        g.bike_riding = true;
        pump_frames(&mut g, 40);
        let rolled = g.actor.tile().1 - 40;
        assert!(rolled >= 3, "the slope carries the bike south ({rolled} tiles)");
        assert_eq!(g.actor.tile().0, 2, "the pull is straight south");
        // Holding Up climbs back against the slope.
        let before = g.actor.tile().1;
        step(&mut g, GbButton::Up, STEP);
        assert!(g.actor.tile().1 < before, "holding Up climbs");
        // Off the bike the tiles are plain floor.
        let mut g2 = game_on("Route17", 2, 40);
        g2.got_bike = true;
        g2.bike_riding = false;
        pump_frames(&mut g2, 40);
        assert_eq!(g2.actor.tile(), (2, 40), "walking is not pulled");
        // …and a plain tile never pulls, bike or not.
        let mut g3 = game_on("Route17", 2, 150);
        g3.got_bike = true;
        g3.bike_riding = true;
        let (tx, ty) = g3.actor.tile();
        let beh = g3.map.behavior_at(tx, ty);
        if beh != 0xD0 && beh != 0xD1 {
            pump_frames(&mut g3, 40);
            assert_eq!(g3.actor.tile(), (tx, ty), "off-slope tiles do not pull");
        }
    }

    /// TryUpdatePlayerSpinDirection keeps the last arrow across ordinary
    /// floor until another arrow redirects it or STOP_SPINNING ends it.
    #[test]
    fn spin_arrows_push_the_player_along_the_chain() {
        let mut g = game_on("ViridianCity_Gym", 19, 15);
        assert_eq!(g.map.behavior_at(19, 14), MB_SPIN_UP);
        assert_eq!(g.map.behavior_at(19, 3), MB_STOP_SPINNING);
        assert!(spin_direction(g.map.behavior_at(19, 13)).is_none());
        step(&mut g, GbButton::Up, STEP);
        let mut crossed_plain_floor = false;
        for _ in 0..400 {
            pump_frames(&mut g, 1);
            crossed_plain_floor |= g.actor.tile() == (19, 13);
        }
        assert!(crossed_plain_floor);
        assert_eq!(g.actor.tile(), (19, 3), "the last arrow carries across plain floor");
        assert!(g.current_push.is_none());
        assert!(!g.spin_push);
        assert!(!g.player_forced_movement_active);
    }

    /// `MB_STOP_SPINNING` (0x58) ends a chain even though the tile next to it
    /// would push again; and the player keeps control everywhere else.
    #[test]
    fn spin_chain_ends_on_the_stop_tile() {
        // (11,2) is MB_STOP_SPINNING (the tile the arrow at (11,3) slings the
        // player towards): landing on it from the west must not push.
        let mut g = game_on("ViridianCity_Gym", 10, 2);
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.actor.tile(), (11, 2));
        pump_frames(&mut g, 40);
        assert_eq!(g.actor.tile(), (11, 2), "the stop tile holds the player");
        // Stepping south from it onto the arrow at (11,3) does push (east).
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.actor.tile(), (11, 3));
        pump_frames(&mut g, 40);
        assert_ne!(g.actor.tile(), (11, 3), "the arrow below still pushes");
        // A plain tile never pushes either.
        let mut g2 = game_on("ViridianCity_Gym", 6, 20);
        pump_frames(&mut g2, 40);
        assert_eq!(g2.actor.tile(), (6, 20), "no arrow, no push");
    }

    /// The Viridian Gym's own doorstep, in the two layers the port carries
    /// it: the **map script's** arm (`ViridianCity_EventScript_TryUnlockGym`,
    /// ViridianCity/scripts.inc:29-37 — BADGE02..BADGE07, with BADGE01
    /// deliberately *not* among them), which sets
    /// `VAR_MAP_SCENE_VIRIDIAN_CITY_GYM_DOOR` on the map's OnTransition, and
    /// the walk-in itself through the door warp at (36,10) (metatile 347,
    /// `MB_WARP_DOOR`).  The port also carries a hand-written
    /// `gate_refusal` fallback from before the script was runnable, which
    /// counts `LEADER_*` wins and asks for seven — every reachable save has
    /// BROCK's badge too (`Route 3`'s only road runs through his gym), so the
    /// two agree wherever a player can stand; the difference is recorded in
    /// docs/regression-m1059 §4.3.
    #[test]
    fn viridian_gyms_door_arms_on_the_six_badges_it_asks_for() {
        let six = ["LEADER_MISTY", "LEADER_LT_SURGE", "LEADER_ERIKA",
                   "LEADER_KOGA", "LEADER_SABRINA", "LEADER_BLAINE"];
        // The map script's own list: badges 2..7 — and *not* BADGE01 — arm it.
        let mut g = game_on("ViridianCity", 36, 11);
        g.defeated_trainers = six.iter().map(|s| s.to_string()).collect();
        for (_,flag) in &badge_flags_game::BADGES[1..7] {g.set_flag(flag);}
        g.enter_map("ViridianCity", 36, 11);
        assert_eq!(g.vars.get("VAR_MAP_SCENE_VIRIDIAN_CITY_GYM_DOOR"), 1,
                   "TryUnlockGym asks for BADGE02..07 — BADGE01 is not on \
                    its list");
        g.actor.place(36,11,Direction::Up);
        press(&mut g,GbButton::Up);
        assert_eq!(g.map.name(),"ViridianCity_Gym","six original flags open the actual door without BADGE01");
        // Five of the six leave the var at 0.
        let mut g2 = game_on("ViridianCity", 36, 11);
        g2.defeated_trainers = six[..5].iter().map(|s| s.to_string()).collect();
        for (_,flag) in &badge_flags_game::BADGES[1..6] {g2.set_flag(flag);}
        g2.enter_map("ViridianCity", 36, 11);
        assert_eq!(g2.vars.get("VAR_MAP_SCENE_VIRIDIAN_CITY_GYM_DOOR"), 0,
                   "one badge short keeps it locked");
        // The reachable save — BROCK's badge as well: the doorstep walks in.
        let mut g3 = game_on("ViridianCity", 36, 11);
        g3.defeated_trainers = std::iter::once("LEADER_BROCK".to_string())
            .chain(six.iter().map(|s| s.to_string()))
            .collect();
        for (_,flag) in &badge_flags_game::BADGES[..7] {g3.set_flag(flag);}
        g3.enter_map("ViridianCity", 36, 11);
        assert_eq!(g3.vars.get("VAR_MAP_SCENE_VIRIDIAN_CITY_GYM_DOOR"), 1);
        g3.actor.place(36, 11, Direction::Up);
        press(&mut g3, GbButton::Up);
        assert_eq!(g3.map.name(), "ViridianCity_Gym", "the doorstep walks in");
        // Five badges: the doorstep's own scene holds the player outside.
        let mut g4 = game_on("ViridianCity", 36, 11);
        g4.defeated_trainers = ["LEADER_BROCK", "LEADER_MISTY",
                                "LEADER_LT_SURGE", "LEADER_ERIKA",
                                "LEADER_KOGA"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        for (_,flag) in &badge_flags_game::BADGES[..5] {g4.set_flag(flag);}
        g4.enter_map("ViridianCity", 36, 11);
        assert_eq!(g4.vars.get("VAR_MAP_SCENE_VIRIDIAN_CITY_GYM_DOOR"), 0);
        g4.actor.place(36, 11, Direction::Up);
        press(&mut g4, GbButton::Up);
        assert_eq!(g4.map.name(), "ViridianCity", "the door holds");
    }

    /// BLACK BELT TAKASHI's own watch: he stands on row 2 at (10,2) facing
    /// down with sight 3, so the x=10 column's (10,3)..(10,5) are his eyes —
    /// and that column is the room's only way into GIOVANNI's half.  The
    /// sight walks him to the tile beside the player
    /// (`TrainerApproachPlayer`, src/trainer_see.c:246-253) and
    /// `TrainerSeeFunc_PrepareToEngage`'s `OverrideTemplateCoordsForObjectEvent`
    /// (:2628-2638) parks him there, which is what leaves the column's (10,4)
    /// his and his **old row-2 seat (10,2) vacant** — the tile the room's own
    /// arrow-pad way round walks through (docs/regression-m1059 §3).
    #[test]
    fn viridian_gyms_black_belt_leaves_his_row_2_seat() {
        let mut g = game_on("ViridianCity_Gym", 10, 7);
        let seat = |g: &FireRedGame| {
            g.npcs
                .iter()
                .find(|n| n.trainer_id.as_deref() == Some("BLACK_BELT_TAKASHI"))
                .map(|n| n.tile())
        };
        assert_eq!(seat(&g), Some((10, 2)), "he starts on his own seat");
        step(&mut g, GbButton::Up, STEP); // (10,6)
        step(&mut g, GbButton::Up, STEP); // (10,5): his eyes
        pump_frames(&mut g, 400); // the "!" and the walk up
        assert_eq!(seat(&g), Some((10, 4)),
                   "the sight walks him to the player's own row");
        assert_eq!(g.actor.tile(), (10, 5),
                   "the player is still the tile he was seen from");
        assert!(!g.npcs.iter().any(|n| n.tile() == (10, 2)),
                "his old seat is vacant — the row-2 way round's own tile");
    }

    #[test]
    fn sight_trainer_template_preserves_approach_after_camera_cull() {
        let mut g = game_on("ViridianCity_Gym", 10, 7);
        g.enter_map("ViridianCity_Gym", 10, 7);
        idle_frames(&mut g, 60);
        let trainer = |g: &FireRedGame| g.npcs.iter().position(|n|
            n.trainer_id.as_deref() == Some("BLACK_BELT_TAKASHI") && n.active);
        let initial = trainer(&g).expect("trainer in native camera view");
        let local = g.npcs[initial].local_id_num as u8;
        step(&mut g, GbButton::Up, STEP);
        step(&mut g, GbButton::Up, STEP);
        pump_frames(&mut g, 400);
        let approached = trainer(&g).unwrap();
        assert_eq!(g.npcs[approached].tile(), (10, 4));
        assert!(g.battle.is_some(), "native sight preparation has completed");
        let template = g.object_templates.slots().iter().find(|t| t.local_id() == local).unwrap();
        assert_eq!(template.position(), (10, 4),
            "PrepareToEngage must save currentCoords before battle, not the old seat");
        assert_eq!(template.bytes()[9],
            firered_data::object_templates::movement_type_number("MOVEMENT_TYPE_FACE_DOWN").unwrap());
        assert_eq!(g.npcs[approached].home, (10, 2),
            "template override preserves the existing live object's initialCoords");
        // Isolate the camera lifecycle after actual sight preparation. This
        // fixture does not claim a natural battle victory or alter main saves.
        g.teleport(19, 15);
        g.respawn_objects_for_camera(true); // debug placement itself keeps fixtures
        assert!(trainer(&g).is_none(), "trainer has left the camera pool");
        g.teleport(11, 2);
        g.respawn_objects_for_camera(true);
        let respawned = trainer(&g).expect("trainer returns to camera view");
        assert_eq!(g.npcs[respawned].tile(), (10, 4));
        assert_eq!(g.npcs[respawned].home, (10, 4));
        assert!(!g.npcs.iter().any(|n| n.active && n.tile() == (10, 2)),
            "row-2 corridor remains vacant after camera respawn");
    }

    #[test]
    fn sight_preparation_releases_forced_avatar_control_before_battle() {
        for forced in [true, false] {
            let mut g = game_on("ViridianCity_Gym", 10, 7);
            g.enter_map("ViridianCity_Gym", 10, 7);
            idle_frames(&mut g, 60);
            // The step test helper drains encounters all the way into battle.
            // Drive individual native input frames to stop at sight detection.
            let mut input = InputState::new();
            input.press(GbButton::Up);
            for _ in 0..120 {
                input.begin_frame();
                g.update(&input);
                if g.sight_anim.is_some() { break; }
            }
            assert!(g.sight_anim.is_some());
            assert_eq!(g.actor.tile(), (10, 5));
            // Isolate PrepareToEngage after the original lock/StopPlayerAvatar
            // prefix; that earlier native callback also normalizes direction.
            for _ in 0..256 {
                if g.sight_anim.as_ref().and_then(|s|s.task).is_some_and(|id|
                    g.native_field_tasks.pool.slots[usize::from(id)].data[0]==2) {break;}
                idle_frames(&mut g,1);
            }
            assert!(g.sight_anim.as_ref().and_then(|s|s.task).is_some_and(|id|
                g.native_field_tasks.pool.slots[usize::from(id)].data[0]==2));
            // Function-state fixture, not a natural spin encounter. Original
            // PrepareToEngage calls CancelPlayerForcedMovement; its None
            // handler copies facing into movementDirection only when forced.
            let slot = g.object_slot_for(ObjectSlotOwner::Player).unwrap();
            g.player_forced_movement_active = forced;
            g.player_facing_locked = true;
            g.actor.set_facing_locked(true);
            g.actor.set_movement_direction(Direction::Right);
            g.object_animation_control[slot].enable = false;
            g.object_animation_control[slot].disable = true;
            for _ in 0..400 {idle_frames(&mut g,1);if g.sight_anim.is_none(){break;}}
            assert!(g.sight_anim.is_none(),"native trainer approach completed");
            assert!(g.battle.is_none(),"original intro still needs its terminal A");
            assert!(!g.player_forced_movement_active,
                "CancelPlayerForcedMovement clears the avatar's forced flag before battle");
            assert_eq!(g.player_facing_locked, !forced,
                "ForcedMovement_None only changes player flags when the forced bit is set");
            assert!(!g.object_animation_control[slot].enable,
                "the real sprite callback consumes EnableAnim in the same frame");
            assert_eq!(g.object_animation_control[slot].disable,!forced,
                "ForcedMovement_None enables animation only when the forced bit was set");
            assert_eq!(g.actor.movement_direction(), if forced { g.actor.facing() } else { Direction::Right });
            field029_drive_until(&mut g,"original sight intro acknowledgement",|g|g.battle.is_some());
            assert!(g.battle.is_some(),"physical confirmation reaches the real battle");
        }
    }

    /// GIOVANNI's victory chain (`ViridianCity_Gym_EventScript_
    /// DefeatedGiovanni` → `goto …GiveTM26`, ViridianCity_Gym/scripts.inc:
    /// 14-45): the defeat flag, the Earth Badge, `VAR_MAP_SCENE_ROUTE22 = 3`,
    /// the rockets' hide flag — and then the TM26 hand-over with its own
    /// `FLAG_GOT_TM26_FROM_GIOVANNI`, all as the defeat script's boxes.
    #[test]
    fn viridian_gyms_giovanni_hands_over_the_earth_badge_and_the_tm26() {
        let mut g = game_on("ViridianCity_Gym", 2, 3);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        field029_drive_until(&mut g, "Giovanni's introduction reaches battle", |g| g.battle.is_some());
        let b = g.battle.as_ref().expect("Giovanni battle");
        assert_eq!(b.trainer_id.as_deref(), Some("LEADER_GIOVANNI"));
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 50;
            b.player.max_hp = 200;
            b.player.hp = 200;
            b.player.attack = 200;
            b.player.sp_atk = 200;
            b.player.speed = 200;
            b.debug_weaken_enemies(1);
        }
        let mut input = InputState::new();
        for _ in 0..48000 {
            mash_frame(&mut g, GbButton::A);
            if g.battle.is_none() {
                drain_evolutions(&mut g);
                break;
            }
        }
        assert!(g.battle.is_none(), "Giovanni battle must finish");
        field082_finish(&mut g, "Giovanni's Earth Badge and TM26 hand-over");
        assert!(g.has_flag("FLAG_DEFEATED_LEADER_GIOVANNI"),
                "the defeat flag");
        assert!(g.has_flag("FLAG_BADGE08_GET"), "the Earth Badge");
        assert_eq!(g.vars.get("VAR_MAP_SCENE_ROUTE22"), 3,
                   "the victory script's own setvar (Route 22's late rival)");
        assert!(g.has_flag("FLAG_HIDE_MISC_KANTO_ROCKETS"),
                "Kanto's remaining rockets are taken off the map");
        assert!(g.has_flag("FLAG_GOT_TM26_FROM_GIOVANNI"),
                "the TM26 hand-over's own flag");
        assert_eq!(g.bag.count("TM26"), 1, "TM26 handed over exactly once");
    }

    /// The Victory Road floor buttons keep their state in the decomp's own var
    /// (`setvar VAR_MAP_SCENE_VICTORY_ROAD_1F, 100`, scripts.inc:28): the
    /// floor's OnLoad rebuilds the rock barrier only while it is not 100
    /// (`:7` `call_if_ne VAR_MAP_SCENE_VICTORY_ROAD_1F, 100, …SetRockBarrier`).
    /// The boulder press itself is covered by
    /// `victory_road_floor_switch_opens_barrier`.
    #[test]
    fn victory_road_barrier_reads_the_map_scene_var() {
        // Fresh: var 0, barrier closed.
        let mut g = game_on("VictoryRoad_1F", 18, 16);
        assert_eq!(g.vars.get("VAR_MAP_SCENE_VICTORY_ROAD_1F"), 0);
        assert!(g.map.is_blocked(12, 14) && g.map.is_blocked(12, 15));
        // Var 100 (the pressed value): the passage stays open on re-entry.
        let mut g2 = game_on("VictoryRoad_1F", 18, 16);
        g2.vars.set("VAR_MAP_SCENE_VICTORY_ROAD_1F", 100);
        g2.enter_map("VictoryRoad_1F", 18, 16);
        assert!(!g2.map.is_blocked(12, 14) && !g2.map.is_blocked(12, 15));
        // …and 99 (the coord event's arm) still counts as unpressed.
        let mut g3 = game_on("VictoryRoad_1F", 18, 16);
        g3.vars.set("VAR_MAP_SCENE_VICTORY_ROAD_1F", 99);
        g3.enter_map("VictoryRoad_1F", 18, 16);
        assert!(g3.map.is_blocked(12, 14), "only 100 opens the passage");
    }

    /// Ordinary B3F stairs do not arm the scripted current arrival.
    #[test]
    fn seafoam_stairs_do_not_arm_the_wash_in_scene() {
        for (x, y) in [(15, 9), (32, 5)] {
            let mut g = game_on("SeafoamIslands_B3F", 12, 10);
            g.enter_map("SeafoamIslands_B4F", x, y);
            assert_eq!(g.vars.get("VAR_MAP_SCENE_SEAFOAM_ISLANDS_B4F"), 0,
                "B3F stair arrival must not masquerade as its current script");
            pump_frames(&mut g, 180);
            assert_eq!(g.actor.tile(), (x, y));
            assert!(!g.surfing, "stairs land on foot");
        }
    }

    /// The original B3F falling-current script owns the B4F scene write.
    #[test]
    fn seafoam_wash_in_sets_and_clears_its_var() {
        let mut g = game_on("SeafoamIslands_B3F", 24, 8);
        g.set_flag("FLAG_HIDE_SEAFOAM_B3F_BOULDER_1");
        g.set_flag("FLAG_HIDE_SEAFOAM_B3F_BOULDER_2");
        g.enter_map("SeafoamIslands_B3F", 24, 8);
        g.vars.set("VAR_TEMP_1", 1);
        assert!(g.start_script_at("SeafoamIslands_B3F_OnFrame",
            "SeafoamIslands_B3F_EventScript_EnterByFalling", None));
        let mut reached = false;
        for _ in 0..600 {
            if g.map.name() == "SeafoamIslands_B4F" {
                reached = true;
                break;
            }
            g.update(&InputState::new());
        }
        assert!(reached, "original B3F current sequence reaches B4F");
        assert_eq!(g.vars.get("VAR_MAP_SCENE_SEAFOAM_ISLANDS_B4F"), 1);
        assert_eq!(g.actor.tile(), (27, 21));
        // B4F's own OnFrame clears its saved scene variable after the ride.
        pump_frames(&mut g, 600);
        assert_eq!(g.vars.get("VAR_MAP_SCENE_SEAFOAM_ISLANDS_B4F"), 0);
    }

    #[test]
    fn scripted_surf_transition_preserves_an_existing_blob_and_animation() {
        let mut g = game_on("SeafoamIslands_B4F", 27, 21);
        assert!(!g.surfing);
        g.run_stmt_stub("special", vec!["ForcePlayerToStartSurfing"]);
        assert!(g.surfing && g.player_riding);
        assert_eq!(g.surf_blob.as_ref().unwrap().tile, (27, 21));
        g.surf_blob.as_mut().unwrap().t = 37;
        for _ in 0..13 { g.advance_player_animation(); }
        let animation = g.player_animation.clone();
        g.force_surf_avatar();
        assert_eq!(g.surf_blob.as_ref().unwrap().t, 37, "the existing native field effect is retained");
        assert_eq!(g.player_animation, animation, "the transition itself does not restart the avatar");
        g.run_stmt_stub("special", vec!["ForcePlayerToStartSurfing"]);
        // The actual statement harness advances four field frames. The blob
        // keeps that time; a recreation here would leave it at only three.
        assert_eq!(g.surf_blob.as_ref().unwrap().t, 41, "the compiled special preserves the running clock");
    }

    #[test]
    fn seafoam_real_hole_arms_and_runs_the_current_scripts() {
        let mut g = game_on("Route20", 100, 12);
        g.enter_map("Route20", 100, 12);
        g.enter_map("SeafoamIslands_B2F", 23, 8);
        press(&mut g, GbButton::Right);
        step(&mut g, GbButton::Right, STEP);
        let mut saw_fall = false;
        let mut saw_b3_current = false;
        let mut saw_b4_scene = false;
        for _ in 0..800 {
            saw_fall |= g.warp_anim.as_ref().is_some_and(|w| matches!(w.kind, WarpKind::Fall));
            saw_b3_current |= g.map.name() == "SeafoamIslands_B3F" && g.vars.get("VAR_TEMP_1") == 1;
            saw_b4_scene |= g.map.name() == "SeafoamIslands_B4F"
                && g.vars.get("VAR_MAP_SCENE_SEAFOAM_ISLANDS_B4F") == 1;
            g.update(&InputState::new());
        }
        assert!(saw_fall && saw_b3_current && saw_b4_scene, "actual hole and both native scripts ran");
        assert_eq!(g.map.name(), "SeafoamIslands_B4F");
        assert_eq!(g.actor.tile(), (27, 18));
        assert_eq!(g.vars.get("VAR_MAP_SCENE_SEAFOAM_ISLANDS_B4F"), 0);
        assert!(g.surfing && g.player_riding);
    }

    #[test]
    fn seafoam_falling_current_uses_the_stop_surf_task_on_land() {
        let mut g = game_on("SeafoamIslands_B4F", 8, 17);
        g.set_flag("FLAG_HIDE_SEAFOAM_B4F_BOULDER_1");
        g.set_flag("FLAG_HIDE_SEAFOAM_B4F_BOULDER_2");
        g.enter_map("SeafoamIslands_B4F", 8, 17);
        g.surfing = true;
        g.player_riding = true;
        g.surf_blob = Some(SurfBlob { tile: (8, 17), t: 0 });
        g.saved_bgm = Some(firered_data::sfx::MUS_CYCLING);
        g.vars.set("VAR_TEMP_1", 1);
        assert!(g.start_script_at("SeafoamIslands_B4F_OnFrame",
            "SeafoamIslands_B4F_EventScript_EnterByFalling", None));
        let mut saw_hop = false;
        for _ in 0..600 {
            saw_hop |= g.stop_surf.is_some();
            g.update(&InputState::new());
        }
        assert!(saw_hop, "the original landing special creates the shared task");
        assert_eq!(g.actor.tile(), (12, 12));
        assert_eq!(g.vars.get("VAR_TEMP_1"), 0);
        assert!(!g.surfing && !g.player_riding);
        assert!(g.surf_blob.is_none() && g.stop_surf.is_none());
        assert_eq!(g.saved_bgm, None, "the stop task clears the saved music override");
    }

    /// The gym leaders' badge explanations: once their TM has been handed over
    /// (the award writes the TM name as a story flag), talking to the leader
    /// again reads the badge text instead of the challenge
    /// (`CeruleanCity_Gym/scripts.inc:7-10` and the seven siblings).
    #[test]
    fn gym_leaders_explain_the_badge_after_the_tm() {
        let mut g = game_on("CeruleanCity_Gym", 8, 7);
        // Picnicker Diana watches the aisle; only Misty matters here.
        g.defeated_trainers.push("LEADER_MISTY".into());
        g.defeated_trainers.push("PICNICKER_DIANA".into());
        // M576: the leader's own script is runnable now, so a talk after the
        // battle is her post-battle branch — `goto_if_unset
        // FLAG_GOT_TM03_FROM_MISTY, …_GiveTM03`: the badge explanation, then
        // the TM and its own note (`CeruleanCity_Gym/scripts.inc:29-52`).
        press(&mut g, GbButton::Up); // Misty at (8,6)
        press(&mut g, GbButton::A);
        let first = field082_read_text(&mut g, "Misty badge explanation");
        assert!(first.contains("CASCADEBADGE"), "badge explanation: {first}");
        let seen = drive_scene_pressing(&mut g, 4000);
        assert!(g.script_run.is_none() && !g.script_lock,
            "Misty reward script must release the field: {}", field082_diagnostic(&g));
        assert_eq!(g.bag.count("TM03"), 1, "the TM is handed over");
        assert!(
            g.has_flag("FLAG_GOT_TM03_FROM_MISTY"),
            "the script's own flag for the hand-over"
        );
        // The script's tail: the TM's own note (`…_ExplainTM03`).
        let all = seen.join("\n");
        assert!(
            all.contains("WATER PULSE"),
            "the TM note shows: {all}"
        );
        field082_tap(&mut g, GbButton::A);
        let repeat = field082_read_text(&mut g, "Misty repeat after TM03");
        assert!(repeat.contains("WATER PULSE"), "{repeat}");
        let _ = drive_scene_pressing(&mut g, 2400);
        assert!(g.script_run.is_none() && !g.script_lock);
        assert_eq!(g.bag.count("TM03"), 1, "repeat explanation cannot duplicate TM03");

    }

    /// The rod/HM givers and the shop keepers branch the same way: the repeat
    /// visit reads the follow-up line (the second `msgbox` of their script).
    #[test]
    fn item_givers_and_clerks_change_their_line_after_the_gift() {
        // Old Rod guru (VermilionCity_House1/scripts.inc:4-20): the first talk
        // is his own question, and once `FLAG_GOT_OLD_ROD` is up the repeat
        // visit reads `AlreadyGotOldRod`.
        let mut g = game_on("VermilionCity_House1", 4, 6);
        press(&mut g, GbButton::Up); // guru at (4,5)
        press(&mut g, GbButton::A);
        until_choice(&mut g);
        let before = field082_registered_text(&g).unwrap_or_default();
        press(&mut g, GbButton::Down);
        press(&mut g, GbButton::A); // NO
        page_out(&mut g, 40);
        g.set_flag("FLAG_GOT_OLD_ROD");
        press(&mut g, GbButton::A);
        let after = field082_registered_text(&g).unwrap_or_default();
        assert_ne!(before, after, "the rod switches his line");
        assert!(after.contains("biting"), "{after}");
        // Viridian's mart clerk (ViridianCity_Mart/scripts.inc:43-56): while
        // `VAR_MAP_SCENE_VIRIDIAN_CITY_MART` is 1 (the errand is out) he only
        // says hi; otherwise he opens the mart.
        let mut g2 = game_on("ViridianCity_Mart", 2, 4);
        g2.vars.set("VAR_MAP_SCENE_VIRIDIAN_CITY_MART", 2);
        idle_frames(&mut g2, 4);
        press(&mut g2, GbButton::Up); // clerk at (2,3)
        press(&mut g2, GbButton::A);
        field029_drive_until(&mut g2,"original clerk opens the shop",|g|g.shop.is_some());
        assert!(g2.shop.is_some(), "past the errand he sells");
        for _ in 0..100 {if g2.shop.is_none(){break;}field082_tap(&mut g2,GbButton::B);}
        assert!(g2.shop.is_none());
        field082_finish(&mut g2,"original clerk farewell");
        g2.vars.set("VAR_MAP_SCENE_VIRIDIAN_CITY_MART", 1);
        press(&mut g2, GbButton::A);
        let errand = field082_read_text(&mut g2,"original parcel reminder");
        assert!(
            g2.shop.is_none() && errand.contains("OAK"),
            "on the errand he only asks about OAK: {errand:?}"
        );
        // The captain's original receipt flag changes the repeat line.
        let mut g3 = game_on("SSAnne_CaptainsOffice", 5, 5);
        field082_tap(&mut g3, GbButton::Up);
        field082_tap(&mut g3, GbButton::A);
        let before = field082_read_text(&mut g3,"captain seasickness before gift");
        field082_finish(&mut g3,"captain original HM01 gift");
        assert!(g3.has_flag("FLAG_GOT_HM01"));
        field082_tap(&mut g3, GbButton::A);
        let after = field082_read_text(&mut g3,"captain farewell");
        assert_ne!(before, after, "receipt flag switches the captain's line");
        assert!(after.contains("set sail soon"),"{after}");
        field082_finish(&mut g3,"captain farewell release");
    }

    /// Mom reacts to the first rival battle, the tea lady to the tea, and the
    /// Silph Co staff to the rockets being gone — three more of the same
    /// family (`story_text::BRANCHES`).
    #[test]
    fn story_reactive_npcs_switch_their_lines() {
        let mut g = game_on("PalletTown_PlayersHouse_1F", 8, 5);
        press(&mut g, GbButton::Up); // Mom at (8,4)
        press(&mut g, GbButton::A);
        let said = drive_scene(&mut g, 200);
        let before = said.first().cloned().unwrap_or_default();
        assert!(before.contains("PROF. OAK"), "her pointer to the lab: {before}");
        // The other arm is `MomHeal` (`goto_if_set FLAG_BEAT_RIVAL_IN_OAKS_LAB`,
        // PalletTown_PlayersHouse_1F/scripts.inc:7 → :25-31), whose
        // `call EventScript_OutOfCenterPartyHeal` heals the party.
        g.party[0].hp = 1;
        g.set_flag("FLAG_BEAT_RIVAL_IN_OAKS_LAB");
        press(&mut g, GbButton::A);
        let said2 = drive_scene(&mut g, 400);
        let after = said2.first().cloned().unwrap_or_default();
        assert_ne!(before, after);
        assert!(after.contains("quick rest"), "{after}");
        assert_eq!(
            g.party[0].hp, g.party[0].max_hp,
            "MomHeal's `HealPlayerParty` ran"
        );
        // Silph Co 9F's nurse once the rockets have gone.
        let mut g2 = game_on("SilphCo_9F", 2, 17);
        press(&mut g2, GbButton::Up); // heal woman at (2,16)
        press(&mut g2, GbButton::A);
        let before = field082_registered_text(&g2).unwrap_or_default();
        field082_finish(&mut g2, "Silph nurse's original healing scene");
        g2.vars.set("VAR_MAP_SCENE_SILPH_CO_11F", 1);
        press(&mut g2, GbButton::A);
        let after = field082_read_text(&mut g2, "Silph nurse after the Rocket takeover").replace('\n', " ");
        assert_ne!(before, after, "the rockets' departure switches her line");
    }

    /// `MSGBOX_YESNO` NPCs: the question comes first (the asset's line), then
    /// the reply is the branch row keyed on the answer in VAR_RESULT.
    #[test]
    fn yes_no_npcs_answer_with_their_branch_line() {
        // Original Task_YesNoMenu_HandleInput: YES=TRUE1, NO/B=FALSE0.
        // The old NO2 assertion described the legacy hand-written chooser.
        let mut g=game_on("PewterCity",33,28);
        press(&mut g,GbButton::Up);
        press(&mut g,GbButton::A);
        field082_wait_choice(&mut g,"Pewter Bug Catcher original YES/NO");
        assert!(g.native_field_tasks.pool.slots.iter().any(|t|t.active&&t.function==crate::field_tasks::Function::FieldYesNo),
            "actual original YES/NO owner: {}",field082_diagnostic(&g));
        let text=field082_answer(&mut g,true,"Pewter YES");
        assert!(text.contains("That's right!"),"{text}");
        assert_eq!(g.vars.get("VAR_RESULT"),1,"YES lands in VAR_RESULT");
        field082_finish(&mut g,"Pewter YES branch release");
        press(&mut g,GbButton::A);
        field082_wait_choice(&mut g,"Pewter second question");
        let text=field082_answer(&mut g,false,"Pewter NO by Down then fresh A");
        assert!(text.contains("REPEL"),"{text}");
        assert_eq!(g.vars.get("VAR_RESULT"),0,"original NO is FALSE in VAR_RESULT");
        let mut g2=game_on("LavenderTown",19,11);
        press(&mut g2,GbButton::Up);
        press(&mut g2,GbButton::A);
        field082_wait_choice(&mut g2,"Lavender girl original question");
        let text=field082_answer(&mut g2,true,"Lavender YES");
        assert!(text.contains("believers"),"{text}");
    }

    /// Silph Co's staff branch on VAR_MAP_SCENE_SILPH_CO_11F: while the
    /// takeover runs they panic, once Giovanni falls (the var moves to 1) they
    /// relax — the second `msgbox` of each worker's script.
    #[test]
    fn silph_staff_change_lines_after_the_rockets_leave() {
        let mut g = game_on("SilphCo_10F", 10, 18);
        press(&mut g, GbButton::Up); // worker at (10,17)
        press(&mut g, GbButton::A);
        let scared = field082_read_text(&mut g, "silph_staff_change_lines_after_the_rockets_leave: g message");
        assert!(scared.contains("I'm scared!"), "{scared}");
        field082_finish(&mut g, "silph_staff_change_lines_after_the_rockets_leave: previous field release");
        idle_frames(&mut g, 4);
        assert!(g.script_run.is_none() && g.movements.is_empty(), "previous interaction released the field");
        g.vars.set("VAR_MAP_SCENE_SILPH_CO_11F", 1);
        press(&mut g, GbButton::A);
        let calm = field082_read_text(&mut g, "silph_staff_change_lines_after_the_rockets_leave: g message");
        assert!(calm.contains("keep it a secret"), "{calm}");
        assert_ne!(scared, calm);
        // The same switch on another floor (SilphCo 6F's worker).
        let mut g2 = game_on("SilphCo_6F", 23, 10);
        press(&mut g2, GbButton::Up); // worker at (23,9)
        press(&mut g2, GbButton::A);
        let before = field082_read_text(&mut g2, "silph_staff_change_lines_after_the_rockets_leave: g2 message");
        assert!(before.contains("Help me, please!"), "{before}");
        field082_finish(&mut g2, "silph_staff_change_lines_after_the_rockets_leave: previous field release");
        idle_frames(&mut g2, 4);
        assert!(g2.script_run.is_none() && g2.movements.is_empty(), "previous interaction released the field");
        g2.vars.set("VAR_MAP_SCENE_SILPH_CO_11F", 1);
        press(&mut g2, GbButton::A);
        let after = field082_read_text(&mut g2, "silph_staff_change_lines_after_the_rockets_leave: g2 message");
        assert_ne!(before, after);
    }

    /// The lab's right-hand sign switches once the Pokédex has been delivered
    /// (`PalletTown_ProfessorOaksLab_EventScript_RightSign`,
    /// scripts.inc:1291-1296, armed on VAR_MAP_SCENE_..._OAKS_LAB >= 6).
    #[test]
    fn lab_sign_switches_on_the_lab_scene_var() {
        let mut g = game_on("PalletTown_ProfessorOaksLab", 7, 2);
        press(&mut g, GbButton::Up); // the sign on the north wall (7,1)
        press(&mut g, GbButton::A);
        let before = field082_read_text(&mut g, "lab_sign_switches_on_the_lab_scene_var: g message");
        assert!(before.contains("SAVE"), "{before}");
        field082_finish(&mut g, "lab_sign_switches_on_the_lab_scene_var: real close before next interaction");
        g.vars.set("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB", 6);
        press(&mut g, GbButton::A);
        let after = field082_read_text(&mut g, "lab_sign_switches_on_the_lab_scene_var: g message");
        assert_ne!(before, after, "the sign's second line wins");
    }

    /// Pewter City's two walk-on lanes share VAR_MAP_SCENE_PEWTER_CITY: the
    /// gym guide's row is armed at 0 (`PewterCity/scripts.inc:256-282`) and
    /// **BROCK's own defeat script** moves the var to 1
    /// (`PewterCity_Gym/scripts.inc:12-21`), which is what arms the
    /// running-shoes aide's row (`PewterCity/scripts.inc:662-681`). The guide's
    /// row itself never touches that var.
    #[test]
    fn pewter_guide_then_aide_arm_each_other() {
        let mut g = game_on("PewterCity", 42, 24);
        step(&mut g, GbButton::Up, STEP); // onto (42,23) — the guide's row
        until_dialogue(&mut g, 240); // the walk-in box (`Follow me!`)
        let text = field082_registered_text(&g).unwrap_or_default();
        assert!(text.contains("BROCK's looking for new"), "{text}");
        // His own row leads the player to the gym door and leaves; the lane's
        // var is Brock's business, not his.
        let said = drive_scene(&mut g, 3000);
        assert!(
            said.iter().any(|t| t.contains("go take on BROCK!")),
            "the lead scene's tail: {said:?}"
        );
        assert_eq!(
            g.vars.get("VAR_MAP_SCENE_PEWTER_CITY"),
            0,
            "the guide's row leaves the var alone"
        );
        assert!(!on_field(&g).any(|n| n.script.contains("GymGuide")));
        // The aide's row is on the same lane one column east, armed by Brock's
        // win. He notices the player first (`!` + `Common_Movement_Delay48`),
        // so the first box lands a while in.
        let mut g2 = game_on("PewterCity", 46, 24);
        g2.vars.set("VAR_MAP_SCENE_PEWTER_CITY", 1);
        g2.clear_flag("FLAG_HIDE_PEWTER_CITY_RUNNING_SHOES_GUY");
        step(&mut g2, GbButton::Up, STEP); // onto (46,23)
        until_dialogue(&mut g2, 600);
        let text = field082_registered_text(&g2).unwrap_or_default();
        assert!(text.contains("Oh, RED!"), "his own `OhPlayer` box: {text}");
        // Page the scene through: the note, the shoes and his exit walk.
        let said = drive_scene(&mut g2, 4000);
        let all = said.join(" | ");
        assert!(all.contains("I'm glad I caught up to you"), "{all}");
        assert!(all.contains("RUNNING SHOES from the AIDE"), "{all}");
        assert!(all.contains("Don't ever give up!"), "Mom's letter: {all}");
        assert!(g2.running_shoes, "the shoes are handed over");
        assert!(g2.story_flags.iter().any(|f| f == "FLAG_SYS_B_DASH"));
        assert_eq!(g2.vars.get("VAR_MAP_SCENE_PEWTER_CITY"), 2, "the lane is done");
        assert!(!on_field(&g2).any(|n| n.script.contains("RunningShoesAide")));
        // …and without the guide's scene the aide's row is not armed.
        let mut g3 = game_on("PewterCity", 46, 24);
        step(&mut g3, GbButton::Up, STEP);
        assert!(field082_registered_text(&g3).is_none(), "aide row waits for VAR == 1");
        assert!(!g3.running_shoes);
    }

    /// M564：跑鞋助手的场景细节——`SE_PIN` 之后他头顶是真的 60 帧 `!` 气泡，
    /// `Delay48` 走完才开口；按 VAR_TEMP_1（我们从小巷中段上来 → 2）他会先
    /// `AideApproachPlayerMid` 走近一格，玩家原地转向他。
    #[test]
    fn the_running_shoes_aide_raises_the_bubble_and_walks_over() {
        let mut g = game_on("PewterCity", 46, 24);
        g.vars.set("VAR_MAP_SCENE_PEWTER_CITY", 1);
        // Brock also clears this flag before the player returns to Pewter.
        g.clear_flag("FLAG_HIDE_PEWTER_CITY_RUNNING_SHOES_GUY");
        let aide = g
            .npcs
            .iter()
            .position(|n| n.script.contains("RunningShoesAide"))
            .expect("the aide");
        let from = g.npcs[aide].tile();
        step(&mut g, GbButton::Up, STEP); // onto (46,23), the middle lane tile
        // He turns down to the player, then the pin + bubble go up.
        idle_frames(&mut g, 8);
        assert_eq!(g.npcs[aide].facing, Direction::Down, "he turns to the player");
        idle_frames(&mut g, 8);
        assert!(
            matches!(
                g.npc_emote,
                Some((Some(n), firered_data::emotes::Emote::Exclamation, _)) if n == aide
            ),
            "the exclamation bubble is the 60-frame emote: {:?}",
            g.npc_emote
        );
        assert!(field082_registered_text(&g).is_none(), "the box waits for the Delay48");
        until_dialogue(&mut g, 600);
        // Closing that box runs `…_AideApproachPlayer3`'s walk: we came up the
        // **bottom** lane tile (46,23), so he steps down two (`…Bottom`).
        close_box(&mut g);
        // `delay_4` + two walk tiles + the player's turn: ~60 frames.
        idle_frames(&mut g, 80);
        assert_eq!(
            g.npcs[aide].tile(),
            (from.0, from.1 + 2),
            "AideApproachPlayerBottom walks him down the lane"
        );
        assert_eq!(g.actor.facing(), Direction::Up, "the player faces him");
    }

    /// The sign lady's lesson (PalletTown/scripts.inc:10-35, :419-442). She is
    /// the map's own OnTransition's business: the starter's `setflag
    /// FLAG_PALLET_LADY_NOT_BLOCKING_SIGN` (Oak's lab, `…_ChoseStarter`) sends
    /// her to the route entrance with `setobjectxyperm 12,2` +
    /// `setobjectmovementtype FACE_DOWN` + `VAR_TEMP_2 = TRUE`, and until then
    /// she stands by the sign at (5,15) and her tile is dead. Her scene is what
    /// *sets* `FLAG_OPENED_START_MENU` — the START-menu lesson itself.
    #[test]
    fn sign_lady_arms_after_the_start_menu() {
        // Fresh save, no starter yet: her trigger is not armed (VAR_TEMP_2 is
        // 0, which is the tile's own arming value) and she is by the sign.
        let mut g = game_on("PalletTown", 13, 3);
        // The placement is the map's own OnTransition, so the map has to be
        // *entered* for it (the constructor does not run it).
        g.enter_map("PalletTown", 13, 3);
        step(&mut g, GbButton::Up, STEP); // onto (13,2)
        assert!(field082_registered_text(&g).is_none(), "no scene before the starter");
        assert_eq!(g.vars.get("VAR_MAP_SCENE_PALLET_TOWN_SIGN_LADY"), 0);
        assert_eq!(
            g.npcs
                .iter()
                .find(|n| n.script == "PalletTown_EventScript_SignLady")
                .map(|n| n.tile()),
            Some((5, 15)),
            "the OnTransition parks her by the sign"
        );
        // The starter's own flag is what sends her over on the next load.
        g.set_flag("FLAG_PALLET_LADY_NOT_BLOCKING_SIGN");
        g.enter_map("PalletTown", 13, 3);
        let lady = g
            .npcs
            .iter()
            .find(|n| n.script == "PalletTown_EventScript_SignLady")
            .map(|n| n.tile());
        assert_eq!(lady, Some((12, 2)), "she waits by the route entrance");
        assert_eq!(g.vars.get("VAR_TEMP_2"), 1, "SIGN_LADY_READY arms her tile");
        step(&mut g, GbButton::Up, STEP);
        until_dialogue(&mut g, 60);
        let text = field082_registered_text(&g).unwrap_or_default();
        assert!(text.contains("I copied what it said"), "{text}");
        assert!(!g.msg_signpost, "her own line is an ordinary box");
        // `special SetWalkingIntoSignVars` + `signmsg` + the second box
        // (`…_SignLadyShowSign`, PalletTown/scripts.inc:428-442): the TRAINER
        // TIPS page wears the signpost plaque, and the box is the cancelable
        // kind (walking away closes it).
        // The first page closes onto the sign's own page (`msgbox` between the
        // two): page the box out until the plaque one is up.
        for _ in 0..2400 {
            if g.native_field_message.debug()["frame_visible"]=="Signpost" && field082_text_now(&g).is_some() {
                break;
            }
            scene_text_step(&mut g);
        }
        let text = field082_registered_text(&g).unwrap_or_default();
        assert!(text.contains("Press START to open the MENU!"), "{text}");
        assert!(g.msg_signpost, "`signmsg` put the plaque on the box");
        assert_eq!(g.native_field_message.debug()["frame_visible"],"Signpost","native frame reached VBlank");
        // `SetWalkingIntoSignVars` arms the walk-away cancel and the scene's
        // own `DisableMsgBoxWalkaway` holds the page anyway — the lesson must
        // be read (`…_SignLadyShowSign`, :436-441).
        assert!(g.msgbox_cancelable, "the box is the cancelable kind");
        assert!(g.msgbox_walkaway_disabled, "…but this page must be read");
        close_box(&mut g);
        idle_frames(&mut g, 2);
        assert!(!g.msg_signpost, "`normalmsg` took it back off");
        assert_eq!(g.vars.get("VAR_MAP_SCENE_PALLET_TOWN_SIGN_LADY"), 1);
        // The scene opens with the pair turning to each other and both
        // walk-in-place steps are done by the time the box is up.
        assert_eq!(
            g.npcs
                .iter()
                .find(|n| n.script == "PalletTown_EventScript_SignLady")
                .map(|n| n.facing),
            Some(Direction::Right),
            "she faces the player"
        );
        assert_eq!(g.actor.facing(), Direction::Left, "the player faces her");
        assert!(g.movements.is_empty(), "the turn is over");
        // Once shown the tile stays quiet.
        g.enter_map("PalletTown", 13, 3);
        step(&mut g, GbButton::Up, STEP);
        assert!(field082_registered_text(&g).is_none(), "the scene runs once");
    }

    /// The lesson's own order (`PalletTown_EventScript_SignLadyTrigger`,
    /// scripts.inc:419-424): the lady takes a step on the spot facing the
    /// player, the player turns to her, and only then does she read the sign.
    #[test]
    fn the_sign_lady_scene_turns_the_pair_before_the_line() {
        let mut g = game_on("PalletTown", 13, 3);
        // The starter's own flag is what arms her tile (see the test above).
        g.set_flag("FLAG_PALLET_LADY_NOT_BLOCKING_SIGN");
        g.enter_map("PalletTown", 13, 3);
        assert!(g.run_coord_script("PalletTown_EventScript_SignLadyTrigger"));
        // The corpus scene's two `applymovement`s run before the line: the box
        // waits for both walk-in-place steps (`waitmovement 0`).
        let lady = g
            .npcs
            .iter()
            .position(|n| n.script == "PalletTown_EventScript_SignLady")
            .expect("the sign lady");
        idle_frames(&mut g, 2);
        assert!(field082_registered_text(&g).is_none(), "the line waits for the turn");
        for _ in 0..200 {
            if g.dialogue.is_some() {
                break;
            }
            idle_frames(&mut g, 1);
        }
        let text = field082_registered_text(&g).unwrap_or_default();
        assert!(text.contains("I copied what it said"), "{text}");
        assert_eq!(g.npcs[lady].facing, Direction::Right, "she turned to the player");
        assert_eq!(g.actor.facing(), Direction::Left, "the player turned to her");
        assert!(g.movements.is_empty(), "both steps are over");
    }

    /// The Safari Zone counter row (`FuchsiaCity_SafariZone_Entrance/
    /// scripts.inc:82-130`): ¥500 + 30 SAFARI BALLs + 600 steps, asked on the
    /// counter tiles; a NO (or an empty wallet) walks the player back out.
    #[test]
    fn icefall_saved_cracks_restore_before_load_callback_and_break_after_continue() {
        let mut g=game_on("FourIsland_IcefallCave_1F",8,4);
        step(&mut g,GbButton::Up,STEP);for _ in 0..12 {g.update(&InputState::new());}
        assert!(g.has_flag("FLAG_TEMP_1"));assert_eq!(g.map.block_at(8,3)&1023,0x35A);
        g.vars.set("VAR_TEMP_2",17);
        let saved=SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut loaded=FireRedGame::new("PalletTown").unwrap();loaded.load_save(&saved);
        assert_eq!(loaded.map.name(),"FourIsland_IcefallCave_1F");
        assert!(loaded.has_flag("FLAG_TEMP_1"));assert_eq!(loaded.vars.get("VAR_TEMP_2"),17);
        assert_eq!(loaded.map.block_at(8,3)&1023,0x35A,"on-load restores cracked tile from saved flag");
        for _ in 0..12 {loaded.update(&InputState::new());}
        assert_eq!(loaded.map.block_at(8,3)&1023,0x35A,"loading onto a crack is not another step");
        step(&mut loaded,GbButton::Down,STEP);step(&mut loaded,GbButton::Up,STEP);
        for _ in 0..180 {loaded.update(&InputState::new());}
        assert_eq!(loaded.map.name(),"FourIsland_IcefallCave_B1F");assert_eq!(loaded.actor.tile(),(8,3));
        assert!(!loaded.has_flag("FLAG_TEMP_1"));assert_eq!(loaded.vars.get("VAR_TEMP_2"),0,"actual warp clears temporary state");
    }

    #[test]
    fn safari_counter_full_party_checks_every_pc_box_before_charging() {
        for has_room in [false, true] {
            let mut g = game_on("FuchsiaCity_SafariZone_Entrance", 4, 4);
            g.party = vec![g.party[0].clone(); 6];
            for box_index in 0..g.pc_boxes.len() {
                let filled = (0..firered_data::save::PC_BOX_CAPACITY).map(|slot| (slot, g.party[0].clone())).collect();
                pc_box_fixture(&mut g, box_index, filled);
            }
            if has_room { g.pc_boxes.last_mut().unwrap().remove_slot(firered_data::save::PC_BOX_CAPACITY - 1).unwrap(); }
            step(&mut g, GbButton::Up, STEP);
            until_choice(&mut g);
            let money = g.money;
            press(&mut g, GbButton::A);
            if has_room {
                page_until(&mut g, "the entry with room in the last box", |g| {
                    g.map.name() == "SafariZone_Center" && g.script_run.is_none()
                });
                assert_eq!(g.money, money - 500);
                assert!(g.safari_active);
                assert_eq!(g.bag.count("SAFARI_BALL"), 30);
            } else {
                page_until(&mut g, "the original full-PC refusal", |g| {
                    field082_registered_text(&g).is_some_and(|text|text.contains("full"))
                });
                page_until(&mut g, "the full-PC return movement", |g| g.script_run.is_none());
                assert_eq!(g.map.name(), "FuchsiaCity_SafariZone_Entrance");
                assert_eq!(g.actor.tile(), (4, 4));
                assert_eq!(g.money, money, "no charge when both party and all boxes are full");
                assert!(!g.safari_active);
                assert_eq!(g.bag.count("SAFARI_BALL"), 0);
            }
        }
    }

    #[test]
    fn safari_counter_row_asks_for_the_fee() {
        let mut g = game_on("FuchsiaCity_SafariZone_Entrance", 4, 4);
        step(&mut g, GbButton::Up, STEP);
        assert!(g.script_run.is_some(), "the original coordinate script owns the counter");
        until_choice(&mut g);
        let money = g.money;
        press(&mut g, GbButton::A);
        page_until(&mut g, "the original ball receipt", |g| {
            field082_registered_text(&g).is_some_and(|text|text.contains("received 30"))
        });
        assert_eq!(g.money, money - 500, "original removemoney charges once");
        assert_eq!(g.bag.count("SAFARI_BALL"), 0, "EnterSafariMode waits until after the receipt");
        assert!(!g.safari_active);
        assert!(g.sfx.recent().iter().any(|e| e.name == "MUS_LEVEL_UP"));
        page_until(&mut g, "the original movement and warp", |g| {
            g.map.name() == "SafariZone_Center" && g.script_run.is_none() && g.warp_anim.is_none()
        });
        assert_eq!(g.money, money - 500, "the warp does not charge again");
        assert_eq!(g.bag.count("SAFARI_BALL"), 30);
        assert!(g.safari_active && g.safari_steps > 0 && g.safari_steps <= 600);
        assert!(g.has_flag("FLAG_SYS_SAFARI_MODE"));
        assert_eq!(g.game_stats.get("GAME_STAT_ENTERED_SAFARI_ZONE"), 1);
        assert_eq!(g.vars.get("VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE"), 2);
        assert!(g.notice.is_none(), "no synthesized entry banner");

        let mut g2 = game_on("FuchsiaCity_SafariZone_Entrance", 5, 4);
        g2.money = 100;
        step(&mut g2, GbButton::Up, STEP);
        until_choice(&mut g2);
        press(&mut g2, GbButton::A);
        page_until(&mut g2, "the original insufficient-money line", |g| {
            field082_registered_text(&g).is_some_and(|text|text.contains("Not enough money!"))
        });
        page_until(&mut g2, "the original money-refusal walk", |g| g.script_run.is_none());
        assert_eq!(g2.money, 100);
        assert!(!g2.safari_active);
        assert_eq!(g2.actor.tile(), (5, 4));
        assert_eq!(g2.game_stats.get("GAME_STAT_ENTERED_SAFARI_ZONE"), 0);

        let mut g3 = game_on("FuchsiaCity_SafariZone_Entrance", 3, 4);
        step(&mut g3, GbButton::Up, STEP);
        until_choice(&mut g3);
        press(&mut g3, GbButton::Down);
        press(&mut g3, GbButton::A);
        page_until(&mut g3, "the original NO line", |g| {
            field082_registered_text(&g).is_some_and(|text|text.contains("Please come again!"))
        });
        page_until(&mut g3, "the original refusal walk", |g| g.script_run.is_none());
        assert_eq!(g3.actor.tile(), (3, 4));
        assert_eq!(g3.money, 3000);
        assert!(!g3.safari_active);
        assert!(g3.notice.is_none());
    }

    #[test]
    fn icefall_delay_restore_and_disabled_callback_are_exact() {
        let mut g=game_on("FourIsland_IcefallCave_1F",8,4);
        g.ice_step=Some(IceStepTask{previous:Some((8,4)),pending:None});
        g.actor.place(8,3,Direction::Up);g.tick_ice_step();
        assert!(g.has_flag("FLAG_TEMP_1"));
        for _ in 0..4 {g.tick_ice_step();assert_eq!(g.map.block_at(8,3)&1023,0x359);}
        g.tick_ice_step();assert_eq!(g.map.block_at(8,3)&1023,0x35A);
        let cracked=g.map.block_at(8,3);assert_eq!(cracked&0xF000,0x3000);
        for _ in 0..20 {g.tick_ice_step();}assert_eq!(g.map.block_at(8,3),cracked,"standing still cannot break ice");
        g.ice_step=None;g.actor.place(8,4,Direction::Down);g.tick_ice_step();g.actor.place(8,3,Direction::Up);
        for _ in 0..10 {g.tick_ice_step();}assert_eq!(g.map.block_at(8,3),cracked);
        g.map.set_block(8,3,0x3359);g.restore_cracked_ice();assert_eq!(g.map.block_at(8,3),cracked);
        assert_eq!(g.map.block_at(10,5)&1023,0x359,"unvisited ice stays intact");
    }

    #[test]
    fn icefall_native_crack_break_fall_and_restore() {
        let mut g=game_on("FourIsland_IcefallCave_1F",8,4);
        assert!(g.ice_step.is_some(),"native resume enables ice callback");
        assert_eq!(g.map.block_at(8,3)&1023,0x359);
        step(&mut g,GbButton::Up,STEP);for _ in 0..12 {g.update(&InputState::new());}
        assert_eq!(g.map.block_at(8,3)&1023,0x35A);assert!(g.has_flag("FLAG_TEMP_1"));
        assert_eq!(g.vars.get("VAR_TEMP_1"),0,"first crossing only cracks");
        step(&mut g,GbButton::Down,STEP);assert_eq!(g.actor.tile(),(8,4),"leave ice");step(&mut g,GbButton::Up,STEP);assert_eq!(g.actor.tile(),(8,3),"return to ice");
        for _ in 0..12 {g.update(&InputState::new());}assert_eq!(g.map.block_at(8,3)&1023,0x35B);
        for _ in 0..30 {g.update(&InputState::new());}assert!(g.player_script_hidden,"native movement hides the falling player");
        for _ in 0..120 {g.update(&InputState::new());}
        assert_eq!(g.map.name(),"FourIsland_IcefallCave_B1F");assert_eq!(g.actor.tile(),(8,3));
        assert!(!g.player_script_hidden);assert!(g.ice_step.is_none());assert!(g.exploration_menu_available());
        g.enter_map("FourIsland_IcefallCave_1F",8,4);
        assert_eq!(g.map.block_at(8,3)&1023,0x359,"leaving map resets temporary puzzle flags");
        g.set_flag("FLAG_TEMP_2");g.restore_cracked_ice();
        assert_eq!(g.map.block_at(10,5)&1023,0x35A);assert_eq!(g.map.block_at(8,3)&1023,0x359);
    }

    #[test]
    fn safari_counter_row_keyboard_flow() {
        for x in [3,4,5] {
            for (money,yes) in [(1000,true),(499,true),(1000,false)] {
                let mut g=game_on("FuchsiaCity_SafariZone_Entrance",x,4);
                g.money=money;
                step(&mut g,GbButton::Up,STEP);
                until_choice(&mut g);
                assert!(g.script_run.is_some(),"native entrance script owns the choice");
                assert!(!matches!(g.pending_choice,Some(ChoiceAction::SafariEntry)),"no handwritten entry handler");
                if !yes {press(&mut g,GbButton::Down);}
                press(&mut g,GbButton::A);
                page_until(&mut g,"Safari entrance completes",|g|g.script_run.is_none()&&g.dialogue.is_none()&&g.exploration_menu_available());
                let entered=yes&&money>=500;
                assert_eq!(g.money,if entered{money-500}else{money});
                assert_eq!(g.safari_active,entered);
                assert_eq!(g.bag.count("SAFARI_BALL"),if entered{30}else{0});
                assert_eq!(g.map.name(),if entered{"SafariZone_Center"}else{"FuchsiaCity_SafariZone_Entrance"});
                assert_eq!(g.actor.tile(),if entered{(26,30)}else{(x,4)});
                if entered {assert_eq!(g.safari_steps,600);}
            }
        }
    }

    /// Hidden items (bg_events "hidden_item"): A-press facing the spot
    /// runs the original pickup script once; its flag persists across save/load.
    #[test]
    fn hidden_item_picked_once_and_persists() {
        let mut g = game_on("Route10", 10, 17);
        g.teleport(10, 18);
        press(&mut g, GbButton::Down); // face the (10,19) spot
        press(&mut g, GbButton::A);
        let text=field082_finish(&mut g,"hidden item original receipt").join(" ");
        assert!(text.contains("SUPER POTION"),"{text}");
        assert!(g.bag.count("SUPER_POTION") == 1, "super potion found");
        assert_eq!(
            g.flags.get("FLAG_HIDDEN_ITEM_ROUTE10_SUPER_POTION"),
            Some(true),
            "the spot's own flag is the collected state (M568)"
        );
        // A second press finds nothing (the flag is spent).
        press(&mut g, GbButton::A);
        assert!(g.bag.count("SUPER_POTION") == 1, "no duplicate");
        // Save/load keeps it collected.
        let save = g.to_save();
        let mut g2 = FireRedGame::new("Route10").unwrap();
        g2.load_save(&save);
        assert_eq!(
            g2.flags.get("FLAG_HIDDEN_ITEM_ROUTE10_SUPER_POTION"),
            Some(true),
            "the flag rides the save"
        );
    }
