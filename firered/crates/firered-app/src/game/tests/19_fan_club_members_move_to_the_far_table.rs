
    /// M559：粉丝俱乐部成员的换桌（`…_UpdateFanMemberPositions` 的
    /// `setobjectxyperm`，`SaffronCity_PokemonTrainerFanClub/scripts.inc:
    /// 76-152`）：不是粉丝的人坐远桌。
    #[test]
    fn fan_club_members_move_to_the_far_table() {
        let mut g = game_on("SaffronCity_PokemonTrainerFanClub", 7, 14);
        g.fan_club_game_clear(); // members 1-3 are fans, the club is on the map
        g.enter_map("SaffronCity_PokemonTrainerFanClub", 7, 14);
        let tile = |g: &FireRedGame, name: &str| {
            g.npcs
                .iter()
                .find(|n| n.script.contains(name))
                .map(|n| n.tile())
        };
        assert_eq!(tile(&g, "CrushGirl"), Some((7, 13)), "a fan stays put");
        assert_eq!(tile(&g, "Youngster"), Some((3, 13)));
        assert_eq!(tile(&g, "Gentleman"), Some((3, 12)));
        // Not fans: the five late members sit at the far table.
        assert_eq!(tile(&g, "LittleGirl"), Some((3, 4)));
        assert_eq!(tile(&g, "Rocker"), Some((4, 6)));
        assert_eq!(tile(&g, "Woman"), Some((10, 3)));
        assert_eq!(tile(&g, "Beauty"), Some((7, 5)));
        assert_eq!(tile(&g, "BlackBelt"), Some((9, 6)));

        // Losing the first three fans moves them over too.
        // The original transition only checks all eight flags after meeting.
        g.vars.set("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB", 2);
        g.set_fan_counter(0);
        g.enter_map("SaffronCity_PokemonTrainerFanClub", 7, 14);
        assert_eq!(tile(&g, "CrushGirl"), Some((5, 2)));
        assert_eq!(tile(&g, "Youngster"), Some((7, 4)));
        assert_eq!(tile(&g, "Gentleman"), Some((2, 2)));
    }

    /// M560：走位执行器本身 —— 每帧步进、16 帧一格、`waitmovement` 的等待、
    /// 结束落点与朝向。
    #[test]
    fn movement_task_walks_a_tile_in_sixteen_frames() {
        let mut g = game_on("PewterCity", 33, 18);
        let girl = g
            .npcs
            .iter()
            .position(|n| n.script.contains("GymGuide"))
            .expect("the gym guide is on the map");
        let (x0, y0) = g.npcs[girl].tile();
        // A hand-made sequence: turn, walk left twice, walk up, end.
        use firered_data::movement::{Dir, Instruction, Speed};
        g.movements.push(MovementTask::new(
            Some(girl),
            vec![
                Instruction::Face(Dir::Left),
                Instruction::Walk { dir: Dir::Left, speed: Speed::Normal },
                Instruction::Walk { dir: Dir::Left, speed: Speed::Normal },
                Instruction::Walk { dir: Dir::Up, speed: Speed::Normal },
                Instruction::StepEnd,
            ],
        ));
        // The turn is instant, and the first tile lands on the 16th frame.
        idle_frames(&mut g, 2);
        assert_eq!(g.actor.tile(), (33, 18), "the player stays put");
        assert!(
            g.npcs[girl].px < (x0 * MT) as f32 && g.npcs[girl].px > ((x0 - 1) * MT) as f32,
            "the walk is under way (interpolating): px={}",
            g.npcs[girl].px
        );
        idle_frames(&mut g, 14);
        assert_eq!(g.npcs[girl].tile(), (x0 - 1, y0), "one tile after 16 frames");
        // …and the whole sequence ends on its `step_end`, having walked three.
        idle_frames(&mut g, 60);
        assert_eq!(g.npcs[girl].tile(), (x0 - 2, y0 - 1));
        assert_eq!(g.npcs[girl].facing, Direction::Up, "the last walk's facing");
        assert!(g.movements.is_empty(), "the task retired itself");
    }

    /// The scripted-walk speeds are the ROM's own cadences
    /// (`Speed::frames()`): `walk_slower_*` crosses a tile in 32 frames
    /// (`UpdateWalkSlowerAnim`, src/event_object_movement.c:8959-8973 — a pixel
    /// on every other frame), `walk_slow_*` in 24 (:8989-9001 — three frames
    /// per two pixels) and `walk_slowest_*` in 160 (:9007-9019 — ten frames a
    /// pixel); the fast half is the ROM's `sStepTimes` over the
    /// `sSpeed*StepFuncs` tables (:8925-8931). A scripted `applymovement` of an
    /// NPC is the executor's own path (`MovementTask`'s lerp) — the one the
    /// data's three `walk_slower_*` cutscenes take — where the boulder push was
    /// the table's only other end-to-end user.
    #[test]
    fn scripted_walk_speeds_cross_a_tile_in_their_frames() {
        use firered_data::movement::{Dir, Instruction, Speed};
        for (speed, wanted) in [
            (Speed::Faster, 4),
            (Speed::Fast, 8),
            (Speed::Normal, 16),
            (Speed::Slow, 23),
            (Speed::Slower, 31),
            (Speed::Slowest, 160),
        ] {
            assert_eq!(speed.frames(), wanted, "{speed:?} in the table");
            let mut g = game_on("PewterCity", 33, 18);
            let girl = g
                .npcs
                .iter()
                .position(|n| n.script.contains("GymGuide"))
                .expect("the gym guide is on the map");
            let (x0, y0) = g.npcs[girl].tile();
            g.movements.push(MovementTask::new(
                Some(girl),
                vec![
                    Instruction::Walk { dir: Dir::Left, speed },
                    Instruction::StepEnd,
                ],
            ));
            // The task arms and takes its first pixel on the same tick, so the
            // table's own count is the frame the tile lands on and half of it
            // is the midpoint.
            let half = wanted / 2;
            idle_frames(&mut g, half);
            assert_eq!(
                g.npcs[girl].px,
                (x0 * MT) as f32 - MT as f32 / 2.0,
                "{speed:?}: halfway is eight pixels after {half} frames"
            );
            assert_eq!(g.npcs[girl].py, (y0 * MT) as f32, "{speed:?}: …on the row");
            // …and it lands on the table's own frame, not one early.
            idle_frames(&mut g, wanted - half - 1);
            assert!(
                g.npcs[girl].px > ((x0 - 1) * MT) as f32,
                "{speed:?}: a frame short of the table it is still moving: {}",
                g.npcs[girl].px
            );
            idle_frames(&mut g, 1);
            assert_eq!(
                g.npcs[girl].px,
                ((x0 - 1) * MT) as f32,
                "{speed:?}: the tile after {wanted} frames"
            );
            assert_eq!(g.npcs[girl].tile(), (x0 - 1, y0), "{speed:?}");
            idle_frames(&mut g, 2);
            assert!(g.movements.is_empty(), "{speed:?}: the task retired");
        }

        // The two tables must not be swapped: an in-place step takes
        // `in_place_frames()` (`InitMoveInPlace`'s own 32/16/8/4,
        // src/event_object_movement.c:6155-6255), which for the slow pair is
        // *not* its walking namesake's anim cadence.
        let walk = |speed| Instruction::Walk { dir: Dir::Right, speed }.frames();
        let place = |speed| Instruction::WalkInPlace { dir: Dir::Right, speed }.frames();
        assert_eq!(walk(Speed::Slow), 23, "the anim cadence");
        assert_eq!(place(Speed::Slow), 32, "InitMoveInPlace's 32");
        assert_eq!(walk(Speed::Slowest), 160);
        assert_eq!(walk(Speed::Fast), 8, "MOVE_SPEED_FAST_1's 8 × Step2");
        assert_eq!(walk(Speed::Faster), 4, "MOVE_SPEED_FASTER's 4 × Step4");
        assert_eq!(place(Speed::Faster), 4, "its own 4");
    }

    /// The *player's* scripted walk is that same lerp — `applymovement` hands
    /// any object, the player included, one held movement
    /// (`ScriptMovement_TakeStep`, src/script_movement.c:202-226), so its pixels
    /// come off the action's own speed: `walk_slower_*` crosses a tile in 31
    /// frames (`UpdateWalkSlowerAnim`, src/event_object_movement.c:8959-8973)
    /// and `walk_fast_*` in 8 (`MOVE_SPEED_FAST_1`, :8925-8931) — not the
    /// field's flat pixel a frame. The pad's own walk stays sixteen.
    #[test]
    fn the_players_scripted_walk_takes_the_tables_frames() {
        use firered_data::movement::{Dir, Instruction, Speed};
        for (speed, wanted) in [
            (Speed::Slower, 31),
            (Speed::Slow, 23),
            (Speed::Fast, 8),
            (Speed::Normal, 16),
        ] {
            // House 1F: the clear runway east the walk-rhythm test uses.
            let mut g = game_on("PalletTown_PlayersHouse_1F", 4, 8);
            let x0 = (g.actor.tile().0 * MT) as f32;
            g.movements.push(MovementTask::new(
                None,
                vec![
                    Instruction::Walk { dir: Dir::Right, speed },
                    Instruction::StepEnd,
                ],
            ));
            let half = wanted / 2;
            idle_frames(&mut g, half);
            assert_eq!(
                g.actor.px() - x0,
                MT as f32 / 2.0,
                "{speed:?}: halfway is eight pixels after {half} frames"
            );
            assert_eq!(g.actor.py(), (8 * MT) as f32, "{speed:?}: …on the row");
            idle_frames(&mut g, wanted - half - 1);
            assert!(
                g.actor.px() - x0 < MT as f32,
                "{speed:?}: a frame short of the table it is still moving: {}",
                g.actor.px() - x0
            );
            idle_frames(&mut g, 1);
            assert_eq!(
                g.actor.px() - x0,
                MT as f32,
                "{speed:?}: the tile after {wanted} frames"
            );
            assert_eq!(g.actor.tile(), (5, 8), "{speed:?}");
            idle_frames(&mut g, 2);
            assert!(g.movements.is_empty(), "{speed:?}: the task retired");
        }

        // The pad's own walk is not the executor's: still a pixel a frame,
        // sixteen to the tile (`MOVE_SPEED_NORMAL`) — from standing *facing*
        // the way it walks (a press that turns spends the turn beat first,
        // M994).
        let mut g = game_on("PalletTown_PlayersHouse_1F", 4, 8);
        g.actor.set_facing(Direction::Right);
        let x0 = (g.actor.tile().0 * MT) as f32;
        let mut input = InputState::new();
        input.press(GbButton::Right);
        let mut at = 0u32;
        for frame in 1..=20 {
            input.begin_frame();
            g.update(&input);
            if g.actor.px() - x0 >= MT as f32 {
                at = frame;
                break;
            }
        }
        assert_eq!(at, 16, "the pad's own walk is sixteen frames a tile");
        assert_eq!(g.actor.tile(), (5, 8));
    }

    /// M560：`applymovement` 在飞的时候，方向键与 A 都不生效（`waitmovement`
    /// + `lock`），玩家的脚本走位则由执行器自己驱动。
    #[test]
    fn a_running_movement_owns_the_field() {
        let mut g = game_on("PewterCity", 33, 18);
        let girl = g
            .npcs
            .iter()
            .position(|n| n.script.contains("GymGuide"))
            .expect("the gym guide");
        use firered_data::movement::{Dir, Instruction, Speed};
        g.movements.push(MovementTask::new(
            Some(girl),
            vec![
                Instruction::Walk { dir: Dir::Left, speed: Speed::Normal },
                Instruction::StepEnd,
            ],
        ));
        let start = g.actor.tile();
        // Walking into the guide's tile is ignored while the task runs.
        press(&mut g, GbButton::Left);
        assert_eq!(g.actor.tile(), start, "the buttons are dead");
        // The player's own scripted walk comes from the executor instead.
        g.movements.clear();
        g.movements.push(MovementTask::new(
            None,
            vec![
                Instruction::Walk { dir: Dir::Down, speed: Speed::Normal },
                Instruction::StepEnd,
            ],
        ));
        let y0 = (start.1 * MT) as f32;
        idle_frames(&mut g, 1); // the task arms and takes its first pixel
        assert_eq!(
            g.actor.py() - y0,
            1.0,
            "Speed::Normal is a pixel a frame (the same the field walks)"
        );
        idle_frames(&mut g, 15);
        assert_eq!(g.actor.tile(), (start.0, start.1 + 1), "the player walked");
        assert_eq!(g.actor.py() - y0, MT as f32, "…onto the tile's own pixel");
        assert!(g.movements.is_empty());
    }

    #[test]
    fn icon_effect_resolves_local_identity_instead_of_vector_or_slot() {
        use firered_data::emotes::Emote;
        let mut g = game_on("PewterCity", 33, 18);
        let guide = g.npcs.iter().position(|n| n.active && n.script.contains("GymGuide")).unwrap();
        let identity = g.field_effect_identity(Some(guide)).unwrap();
        g.field_effect_args.insert(0, u16::from(identity.0));
        g.field_effect_args.insert(1, identity.1 & 255);
        g.field_effect_args.insert(2, identity.1 >> 8);
        assert!(g.start_icon_effect("FLDEFF_QUESTION_MARK_ICON"));
        assert_eq!(g.npc_emote.unwrap().0, Some(guide));
        // Recreating the same local object between callbacks follows its new
        // runtime handle, including when the active sprite is invisible.
        let mut replacement = g.npcs[guide].clone();
        replacement.hidden = true;
        g.npcs[guide].active = false;
        let new_handle = g.npcs.len();
        g.npcs.push(replacement);
        g.tick_emote();
        assert_eq!(g.npc_emote.unwrap().0, Some(new_handle));
        // A different identity reusing that storage must not inherit the icon.
        g.npcs[new_handle].local_id_num += 1;
        g.tick_emote();
        assert!(g.npc_emote.is_none());
        g.npcs[new_handle].local_id_num -= 1;
        g.tick_emote();
        assert!(g.npc_emote.is_none(), "a stopped effect cannot revive");
        g.field_effect_args.insert(1, (identity.1 & 255).wrapping_add(1));
        g.start_icon_effect("FLDEFF_QUESTION_MARK_ICON");
        assert!(g.npc_emote.is_none(), "map number is part of NPC identity");
        // Player ID is truncated to u8 and ignores even swapped/invalid maps.
        g.field_effect_args.insert(0, 511);
        g.field_effect_args.insert(1, 254);
        g.field_effect_args.insert(2, 253);
        g.player_script_hidden = true;
        g.start_icon_effect("FLDEFF_SMILEY_FACE_ICON");
        g.tick_emote();
        assert_eq!(g.npc_emote, Some((None, Emote::Smile, 1)));
        g.field_effect_args.insert(0, 0);
        g.start_icon_effect("FLDEFF_SMILEY_FACE_ICON");
        assert!(g.npc_emote.is_none(), "LOCALID_NONE is not the player");
    }

    /// M561：`emote_exclamation_mark` 那一族的走位指令会把 ROM 自己的气泡
    /// （`graphics/misc/emoticons.png` → `FLDEFF_EXCLAMATION_MARK_ICON`）挂在
    /// 对象头上，按 4 / 4 / 52 播完 60 帧（src/trainer_see.c:604-638）。
    #[test]
    fn an_emote_bubble_runs_its_sixty_frame_animation() {
        use firered_data::emotes::Emote as Bubble;
        use firered_data::movement::{Dir, Emote as Kind, Instruction, Speed};
        let mut g = game_on("PewterCity", 33, 18);
        let guide = g
            .npcs
            .iter()
            .position(|n| n.script.contains("GymGuide"))
            .expect("the gym guide");
        g.movements.push(MovementTask::new(
            Some(guide),
            vec![
                Instruction::Emote(Kind::Question),
                Instruction::Walk { dir: Dir::Left, speed: Speed::Normal },
                Instruction::StepEnd,
            ],
        ));
        idle_frames(&mut g, 1); // the emote is begun on the task's first tick
        let (who, emote, t) = g.npc_emote.expect("the bubble went up");
        assert_eq!(who, Some(guide), "it hangs over the object it was raised for");
        assert_eq!(emote, Bubble::Question);
        assert_eq!(t, 1, "the bubble's own clock ticks the same frame");
        let sheet = emote.frames();
        assert_eq!(emote.frame_at(t), sheet[0], "the first frame for 4 ticks");
        idle_frames(&mut g, 3); // t = 4
        let (_, emote, t) = g.npc_emote.expect("still up");
        assert_eq!(t, 4);
        assert_eq!(emote.frame_at(t), sheet[1], "the second frame for 4 more");
        idle_frames(&mut g, 4); // t = 8
        let (_, emote, t) = g.npc_emote.expect("still up");
        assert_eq!(t, 8);
        assert_eq!(emote.frame_at(t), sheet[2], "then the third is held 52 ticks");
        idle_frames(&mut g, 52); // t would be 60
        assert!(g.npc_emote.is_none(), "a bubble is a 60-frame effect");
    }

    /// M561：走位期间 NPC 真的迈腿——`script_step` 让 `npc_frame` 换成步帧
    /// （`NpcTakeStep` 的 sprite 动画，src/event_object_movement.c:8857-8946），
    /// 落格后回到站立帧。
    #[test]
    fn a_walking_object_takes_step_frames() {
        use firered_data::movement::{Dir, Instruction, Speed};
        let mut g = game_on("PewterCity", 33, 18);
        let guide = g
            .npcs
            .iter()
            .position(|n| n.script.contains("GymGuide"))
            .expect("the gym guide");
        let start = (g.npcs[guide].home.0, g.npcs[guide].home.1);
        assert_eq!(g.npcs[guide].facing, Direction::Down);
        let standing = {
            let npc = &g.npcs[guide];
            g.npc_frame(npc).0
        };
        assert_eq!(standing, 0, "facing down, on the still frame");
        g.movements.push(MovementTask::new(
            Some(guide),
            vec![
                Instruction::Walk { dir: Dir::Left, speed: Speed::Normal },
                Instruction::StepEnd,
            ],
        ));
        idle_frames(&mut g, 1);
        assert!(g.npcs[guide].script_step, "the task took the object off its tile");
        // The legs move from the first frame of the step, at the leg the walk
        // rhythm is on — the guide has not walked since the map load, so that
        // is leg A (`SetStepAnimHandleAlternation` reads the sprite's paused
        // index; a map load re-seats it on the face anim, M998 §1). The step
        // *spends* it when it lands, so chained steps alternate.
        let (frame, hflip) = {
            let npc = &g.npcs[guide];
            g.npc_frame(npc)
        };
        assert_eq!((frame, hflip), (7, false), "left's walk-a frame");
        // …and the step lands on the next tile, standing again.
        idle_frames(&mut g, 16);
        assert!(!g.npcs[guide].script_step, "the step frames come off");
        assert_eq!(g.npcs[guide].tile(), (start.0 - 1, start.1));
        assert_eq!(g.npcs[guide].home, start, "walking preserves initialCoords");
        let (frame, _) = {
            let npc = &g.npcs[guide];
            g.npc_frame(npc)
        };
        assert_eq!(frame, 2, "left's standing frame");
        assert!(g.movements.is_empty());
    }

    /// M562：`jump_2_*` 是 32 帧、两格的抛物线（`distanceToTime` /
    /// `sJumpY_High`，src/event_object_movement.c:9050-9101）：先抬起来、
    /// 半程换格、落格回到地面。
    #[test]
    fn a_far_jump_arcs_over_two_tiles() {
        use firered_data::movement::{Dir, Instruction, JumpDistance};
        let mut g = game_on("PewterCity", 33, 18);
        let guide = g
            .npcs
            .iter()
            .position(|n| n.script.contains("GymGuide"))
            .expect("the gym guide");
        let start = (g.npcs[guide].home.0, g.npcs[guide].home.1);
        g.movements.push(MovementTask::new(
            Some(guide),
            vec![
                Instruction::Jump { dir: Dir::Down, distance: JumpDistance::Far, turn: None },
                Instruction::StepEnd,
            ],
        ));
        idle_frames(&mut g, 1);
        let n = &g.npcs[guide];
        assert_eq!(n.facing, Direction::Down, "the jump faces its direction");
        assert_eq!(n.jump_z, -4, "sJumpY_High's first step");
        assert!(!n.script_step, "no legs in the air");
        idle_frames(&mut g, 11); // frame 12 = i >> 1 = 6, the top of the arc
        assert_eq!(g.npcs[guide].jump_z, -12, "the high arc's top");
        assert_eq!(
            (g.npcs[guide].home.0, g.npcs[guide].home.1),
            start,
            "initialCoords remains unchanged while jumping"
        );
        idle_frames(&mut g, 20); // frame 32: landed
        let n = &g.npcs[guide];
        assert_eq!(n.jump_z, 0, "back on the ground");
        assert_eq!(n.tile(), (start.0, start.1 + 2), "two tiles down");
        assert_eq!(n.home,start,"jumping preserves initialCoords");
        assert!(g.movements.is_empty());
    }

    /// M562：`slide_*` 是 `MOVE_SPEED_FASTEST` 的一格（2 帧），滑的时候不迈腿；
    /// `player_run_*` 让玩家跑起来（`StartRunningAnim` = `MOVE_SPEED_FAST_1`，
    /// 8 帧一格），跑完把强制步与跑步标记都放下。
    #[test]
    fn slides_glide_and_the_players_run_is_forced() {
        use firered_data::movement::{Dir, Instruction};
        let mut g = game_on("PewterCity", 33, 18);
        let guide = g
            .npcs
            .iter()
            .position(|n| n.script.contains("GymGuide"))
            .expect("the gym guide");
        let start = (g.npcs[guide].home.0, g.npcs[guide].home.1);
        g.movements.push(MovementTask::new(
            Some(guide),
            vec![Instruction::Slide(Dir::Left), Instruction::StepEnd],
        ));
        idle_frames(&mut g, 1);
        assert!(!g.npcs[guide].script_step, "a slide is not a step");
        idle_frames(&mut g, 2);
        assert_eq!(g.npcs[guide].tile(), (start.0 - 1, start.1), "one tile in two frames");
        assert_eq!(g.npcs[guide].home,start,"sliding preserves initialCoords");
        // The player's own run: forced direction + the actor's run animation.
        let start = g.actor.tile();
        g.movements.push(MovementTask::new(
            None,
            vec![
                Instruction::PlayerRun(Dir::Down),
                Instruction::PlayerRun(Dir::Down),
                Instruction::StepEnd,
            ],
        ));
        let y0 = (start.1 * MT) as f32;
        idle_frames(&mut g, 1);
        assert!(g.player_script_run, "the actor is running");
        let one = g.actor.py() - y0;
        assert_eq!(one, 2.0, "MOVE_SPEED_FAST_1: two pixels a frame");
        idle_frames(&mut g, 1);
        assert_eq!(g.actor.py() - y0 - one, 2.0, "…and the next frame too");
        idle_frames(&mut g, 14);
        assert_eq!(g.actor.tile(), (start.0, start.1 + 2), "two tiles in 16 frames");
        assert!(!g.player_script_run, "the run comes off with the step");
        assert!(g.movements.is_empty());

        // The player's own jump: the arc rides `player_jump_z` while the
        // actor walks the tile.
        use firered_data::movement::JumpDistance;
        let start = g.actor.tile();
        g.movements.push(MovementTask::new(
            None,
            vec![
                Instruction::Jump {
                    dir: Dir::Up,
                    distance: JumpDistance::Normal,
                    turn: None,
                },
                Instruction::StepEnd,
            ],
        ));
        idle_frames(&mut g, 6);
        assert_eq!(g.player_jump_z, -10, "sJumpY_Normal at frame 6");
        idle_frames(&mut g, 11);
        assert_eq!(g.player_jump_z, 0, "the arc comes off on landing");
        assert_eq!(g.actor.tile(), (start.0, start.1 - 1), "one tile up");
        assert!(g.movements.is_empty());
    }

    /// Legacy Cutscene queue: wait only for the named object's movement.
    /// These directly constructed MovementTasks are not the original compiled
    /// Task_ScriptMovement / SCRIPT_MODE_NATIVE wait-return pipeline. The
    /// queue runs before sprites, so it observes completion on the next CB.
    #[test]
    fn waitmovement_holds_the_queue_on_its_own_object() {
        use firered_data::movement::{Dir, Instruction, Speed};
        fn two_walkers(g: &mut FireRedGame) {
            let guide = g
                .npcs
                .iter()
                .position(|n| n.script == "PewterCity_EventScript_GymGuide")
                .expect("the gym guide");
            let museum = g
                .npcs
                .iter()
                .position(|n| n.script == "PewterCity_EventScript_MuseumGuide")
                .expect("the museum guide");
            // The guide's slow step is 16 frames, the museum guide's is 8.
            g.movements.push(MovementTask::new(
                Some(guide),
                vec![
                    Instruction::Walk { dir: Dir::Left, speed: Speed::Normal },
                    Instruction::StepEnd,
                ],
            ));
            g.movements.push(MovementTask::new(
                Some(museum),
                vec![
                    Instruction::Walk { dir: Dir::Down, speed: Speed::Fast },
                    Instruction::StepEnd,
                ],
            ));
            // These direct tasks stand in for two applymovement requests.
            // ScrCmd_applymovement (scrcmd.c983-1003) also writes sMovingNpcId
            // on every request; MovementTask construction alone does not.
            // Establish that initial script-side state for Wait(None).
            g.last_movement_local_id = g.npcs[museum].local_id_num;
        }

        // The scene names the quick walker: it goes on while the slow one
        // still has seven tiles' worth of frames to run.
        let mut g = game_on("PewterCity", 33, 18);
        two_walkers(&mut g);
        g.start_cutscene(vec![
            CutsceneStep::Wait(Some("PewterCity_EventScript_MuseumGuide".into())),
            CutsceneStep::Say("the quick one is done"),
        ]);
        idle_frames(&mut g, 1); // the wait step is taken
        assert_eq!(
            g.movements.iter().filter(|t| t.waited).count(),
            1,
            "only the named walk is watched"
        );
        idle_frames(&mut g, 6);
        assert!(g.dialogue.is_none(), "the field is still busy");
        idle_frames(&mut g, 1); // sprite callback8: it lands
        assert!(g.dialogue.is_none(), "the queue already ran before this sprite pass");
        idle_frames(&mut g, 1); // queue callback9 observes the completed sprite
        assert_eq!(
            g.dialogue.as_ref().map(|d| d.text()).as_deref(),
            Some("the quick one is done"),
            "the scene waits on its own object, not on every walk"
        );
        assert_eq!(g.movements.len(), 1, "the slow walker is still going");

        // The control: the normal step ends in sprite16; queue17 observes it.
        let mut g = game_on("PewterCity", 33, 18);
        two_walkers(&mut g);
        g.start_cutscene(vec![
            CutsceneStep::Wait(Some("PewterCity_EventScript_GymGuide".into())),
            CutsceneStep::Say("the slow one is done"),
        ]);
        idle_frames(&mut g, 15);
        assert!(g.dialogue.is_none(), "the slow walker still has a frame to go");
        assert!(g.movements.len() == 1, "the quick walk is long over");
        idle_frames(&mut g, 1);
        assert!(g.dialogue.is_none(), "sprite16 cannot resume an earlier queue pass");
        idle_frames(&mut g, 1);
        assert_eq!(
            g.dialogue.as_ref().map(|d| d.text()).as_deref(),
            Some("the slow one is done")
        );

        // `waitmovement 0` — the macro's default — is the object the last
        // `applymovement` started: the quick walker again.
        let mut g = game_on("PewterCity", 33, 18);
        two_walkers(&mut g);
        g.start_cutscene(vec![
            CutsceneStep::Wait(None),
            CutsceneStep::Say("the last one is done"),
        ]);
        idle_frames(&mut g, 1);
        let waited: Vec<_> = g.movements.iter().filter(|t| t.waited).collect();
        assert_eq!(waited.len(), 1, "default wait must actually select the last request owner");
        let target = waited[0].target.expect("the last request was an NPC");
        assert_eq!(g.npcs[target].script, "PewterCity_EventScript_MuseumGuide");
        assert_eq!(g.last_movement_local_id, g.npcs[target].local_id_num);
        idle_frames(&mut g, 7);
        assert!(g.dialogue.is_none(), "the final sprite pass does not recurse into the queue");
        idle_frames(&mut g, 1);
        assert_eq!(
            g.dialogue.as_ref().map(|d| d.text()).as_deref(),
            Some("the last one is done")
        );
        assert_eq!(g.movements.len(), 1, "the slow walker is still going");
    }

    /// A wallet short of the price gets `…_Text_NotEnoughMoney` and the can
    /// stays in the machine.
    #[test]
    fn rooftop_vending_machine_refuses_a_short_wallet() {
        for (row, item, money) in [(0, "FRESH_WATER", 199), (1, "SODA_POP", 299), (2, "LEMONADE", 349)] {
            let mut g = game_on("CeladonCity_DepartmentStore_Roof", 10, 4);
            g.text_speed = 2;
            g.money = money;
            g.actor.set_facing(Direction::Up);
            field082_tap(&mut g, GbButton::A);
            page_vending(&mut g);
            for _ in 0..row { field082_tap(&mut g, GbButton::Down); }
            field082_tap(&mut g, GbButton::A);
            let text = field082_finish(&mut g, "original vending insufficient funds").join(" ");
            assert!(text.contains("Oops, not enough money!"), "{text}");
            assert_eq!(g.bag.count(item), 0);
            assert_eq!(g.money, money);
            assert_eq!(g.money_box, None);
        }
    }

    /// The Game Corner's gamblers (`CeladonCity_GameCorner/scripts.inc`: the
    /// FISHER pays 10 coins, the SCIENTIST and GENTLEMAN 20 each): the coins
    /// need the COIN CASE, come once per gambler, and leave him with his
    /// "already got" line.
    #[test]
    fn game_corner_gamblers_pay_once_each() {
        for (name,x,y,dir,qty,flag,offer) in [
            ("Fisher",4,8,Direction::Up,10,"FLAG_GOT_10_COINS_FROM_GAMBLER","DoYouWantToPlay"),
            ("Scientist",13,8,Direction::Up,20,"FLAG_GOT_20_COINS_FROM_GAMBLER","WantSomeCoins"),
            ("Gentleman",16,9,Direction::Down,20,"FLAG_GOT_20_COINS_FROM_GAMBLER_2","HereAreSomeCoinsShoo"),
        ] {
            let mut g=game_on("CeladonCity_GameCorner",x,y);g.text_speed=2;g.actor.set_facing(dir);
            let original=g.coins;
            field082_tap(&mut g,GbButton::A);
            let no_case=field082_finish(&mut g,"original no-case gift refusal").join(" ");
            assert!(no_case.contains("COIN CASE"),"{name}: {no_case}");
            assert_eq!(g.coins,original);assert!(!g.has_flag(flag));
            assert!(g.bag.add("COIN_CASE",1));g.set_flag("FLAG_GOT_COIN_CASE");
            field082_tap(&mut g,GbButton::A);
            field082_read_text(&mut g,"original gambler offer");
            assert_eq!(g.native_field_message.debug()["source"],format!("CeladonCity_GameCorner_Text_{offer}"));
            idle_frames(&mut g,600);assert_eq!(g.coins,original,"read the offer before receiving coins");assert!(!g.has_flag(flag));
            field082_finish(&mut g,"original coin gift and original-facing return");
            assert_eq!(g.coins,original+qty);assert!(g.has_flag(flag));
            field082_tap(&mut g,GbButton::A);field082_finish(&mut g,"original repeat gift guard");
            assert_eq!(g.coins,original+qty,"{name}: no duplicate gift");
        }
    }

    /// A coin case already near MAX_COINS turns the gamblers away
    /// (`checkcoins VAR_TEMP_1` + `goto_if_ge …, …_*NoRoomForCoins`).
    #[test]
    fn game_corner_gamblers_refuse_a_full_coin_case() {
        for (x,y,dir,flag,line) in [
            (4,8,Direction::Up,"FLAG_GOT_10_COINS_FROM_GAMBLER","You don't need my COINS!"),
            (13,8,Direction::Up,"FLAG_GOT_20_COINS_FROM_GAMBLER","You have lots of COINS!"),
            (16,9,Direction::Down,"FLAG_GOT_20_COINS_FROM_GAMBLER_2","You've got plenty of your own COINS!"),
        ] {
            let mut g=game_on("CeladonCity_GameCorner",x,y);g.text_speed=2;g.actor.set_facing(dir);
            assert!(g.bag.add("COIN_CASE",1));g.set_flag("FLAG_GOT_COIN_CASE");g.coins=9995;
            field082_tap(&mut g,GbButton::A);
            let text=field082_finish(&mut g,"original full coin-case refusal").join(" ").split_whitespace().collect::<Vec<_>>().join(" ");
            assert!(text.contains(line),"{text}");assert_eq!(g.vars.get("VAR_TEMP_1"),9995);
            assert_eq!(g.coins,9995);assert!(!g.has_flag(flag));
        }
    }

    /// Mr. Psychic (`SaffronCity_MrPsychicsHouse/scripts.inc:4-19`): the first
    /// talk hands TM29 over, every one after that explains it.
    #[test]
    fn mr_psychic_hands_over_tm29_once() {
        let mut g = game_on("SaffronCity_MrPsychicsHouse", 7, 5);
        press(&mut g, GbButton::Up); // MR. PSYCHIC at (7,4)
        press(&mut g, GbButton::A);
        // His own script (M778): the ask, `checkitemspace`, `giveitem_msg` and
        // the explanation — the TM lands after those boxes.
        let all = field082_finish(&mut g, "Mr. Psychic's original gift and explanation").join(" | ").replace('\n', " ");
        assert_eq!(g.bag.count("TM29"), 1, "TM29 handed over");
        assert!(g.story_flags.iter().any(|f| f == "got_tm29"));
        assert!(g.has_flag("FLAG_GOT_TM29_FROM_MR_PSYCHIC"));
        assert!(all.contains("You wanted this!"), "{all}");
        assert!(all.contains("RED received TM29"), "{all}");
        assert!(all.contains("TM29 is PSYCHIC"), "{all}");

        press(&mut g, GbButton::A);
        let again = field082_registered_text(&g).unwrap();
        assert!(again.contains("You already know, don't you?"), "{again}");
        assert_eq!(g.bag.count("TM29"), 1, "no second TM");
    }

    /// Viridian's TEACHY TV man: at the map var's 0 he is the sleeping road
    /// block and turns you back (`…_TutorialNotReady`), at 2 he repeats the
    /// weakening advice, and with the BOULDER BADGE he only asks about the TV
    /// (`ViridianCity/scripts.inc:97-121`) — the ask and both replies are the
    /// script's own rows.
    #[test]
    fn viridian_teachy_tv_man_asks_after_the_badge() {
        // Var 0: the OnTransition has lain him in front of the road at
        // (21,11) (`…_SetOldManBlockingRoad`), and talking to him is the
        // private-property line.
        let mut g = game_on("ViridianCity", 21, 12);
        // The placement is the map's own OnTransition (`…_SetOldManBlockingRoad`
        // writes his template tile), so the map has to be *entered* for it.
        g.enter_map("ViridianCity", 21, 12);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        until_dialogue(&mut g, 60);
        let before = field082_registered_text(&g).unwrap();
        assert!(before.contains("private property"), "{before}");
        field082_finish(&mut g, "old man's roadblock dialogue releases");
        // Var 2: back at his own tile (events.json), the weakening advice.
        g.vars.set("VAR_MAP_SCENE_VIRIDIAN_CITY_OLD_MAN", 2);
        g.enter_map("ViridianCity", 21, 7);
        press(&mut g, GbButton::Up); // the old man at (21,6)
        press(&mut g, GbButton::A);
        until_dialogue(&mut g, 60);
        let done = field082_registered_text(&g).unwrap();
        assert!(done.contains("weakening the POKéMON"), "{done}");
        field082_finish(&mut g, "old man's completed tutorial dialogue releases");
        // With the badge he only asks about the TV.
        g.set_flag("FLAG_BADGE01_GET");
        press(&mut g, GbButton::A);
        until_choice(&mut g);
        let ask = field082_registered_text(&g).unwrap();
        assert!(ask.contains("is my old TEACHY TV"), "{ask}");
        press(&mut g, GbButton::A); // YES
        // A native yes/no task resumes its script on a later callback; the
        // existing question box is still Some immediately after confirmation.
        for _ in 0..120 {
            if field082_registered_text(&g).is_some_and(|text|text.contains("It's my grandson on the show!")) {break;}
            idle_frames(&mut g,1);
        }
        let yes = field082_registered_text(&g).unwrap();
        assert!(yes.contains("It's my grandson on the show!"), "{yes}");
        // The run ends with its own `release`/`end`, which a bare box close
        // does not wait for (the next talk would be refused mid-run).
        field082_finish(&mut g, "old man's Teachy TV YES response releases");
        press(&mut g, GbButton::A);
        until_choice(&mut g);
        press(&mut g, GbButton::Down); // cursor to NO
        press(&mut g, GbButton::A);
        for _ in 0..120 {
            if field082_registered_text(&g).is_some_and(|text|text.contains("too busy to not even")) {break;}
            idle_frames(&mut g,1);
        }
        let no = field082_registered_text(&g).unwrap();
        assert!(no.contains("too busy to not even"), "{no}");
    }

    /// BILL's PC once the S.S. TICKET is in hand (`Route25_SeaCottage/
    /// scripts.inc:144-151`): it opens his favorite-mon list instead of
    /// showing the teleporter.
    #[test]
    fn bills_pc_opens_the_favorite_mon_list() {
        let mut g = game_on("Route25_SeaCottage", 4, 6);
        g.set_flag("FLAG_GOT_SS_TICKET");
        // `RETURN_AFTER_SS_TICKET` is `FLAG_TEMP_3`, and the cottage's own
        // OnTransition is what sets it (`call_if_set FLAG_GOT_SS_TICKET,
        // …_SetReturnedAfterSSTicket`, scripts.inc:14-17) — the map has to be
        // entered for the PC to answer with the list (M757).
        g.enter_map("Route25_SeaCottage", 4, 6);
        assert!(
            g.has_flag("FLAG_TEMP_3"),
            "the cottage armed the return flag"
        );
        press(&mut g, GbButton::Up); // the PC (a background event) at (4,5)
        press(&mut g, GbButton::A);
        until_dialogue(&mut g, 60);
        let line = field082_registered_text(&g).unwrap();
        assert!(line.contains("BILL's favorite POKéMON list!"), "{line}");
        for (row, species) in ["EEVEE", "FLAREON", "JOLTEON", "VAPOREON"]
            .into_iter()
            .enumerate()
        {
            field029_multichoice(&mut g, "Bill's original favorite-mon list");
            assert_eq!(g.multichoice.as_ref().unwrap().rows()[row], species);
            for _ in 0..5 {
                if g.multichoice.as_ref().unwrap().cursor() == row {
                    break;
                }
                field029_tap(&mut g, GbButton::Down);
            }
            assert_eq!(g.multichoice.as_ref().unwrap().cursor(), row);
            assert!(!g.dex_seen.contains(&species.to_owned()));
            field029_tap(&mut g, GbButton::A);
            field029_wait_until(&mut g, "chosen favorite picture is open", |g| {
                g.field_pictures
                    .visible_mon()
                    .as_ref()
                    .is_some_and(|(name, x, y)| name == species && (*x, *y) == (10, 3))
            });
            assert!(
                g.sfx.recent().iter().any(|event| {
                    event.name == species && event.cry_mode.as_deref() == Some("normal")
                }),
                "ScrCmd_showmonpic calls PlayCry_Script even without a separate playmoncry: {:?}",
                g.sfx.recent()
            );
            assert!(
                !g.dex_seen.contains(&species.to_owned()),
                "SetSeenMon follows hidemonpic"
            );
            field082_capture_color(&mut g, &format!("bill-picture-{species}"));
            field029_tap(&mut g, GbButton::B);
            field029_multichoice(&mut g, "picture returns to the same favorite list");
            assert!(g.field_pictures.mon().is_none());
            assert!(g.dex_seen.contains(&species.to_owned()));
            assert!(!g.dex_caught.contains(&species.to_owned()));
        }
        field029_tap(&mut g, GbButton::B);
        field029_scene_done(&mut g, "Bill's favorite list releases the field");
        assert!(g.multichoice.is_none() && g.field_pictures.mon().is_none());
    }

    /// The Hall of Fame room's Oak has **no script** (`events.json`'s
    /// `script: 0x0`, exactly like the ROM's), so talking to him opens
    /// nothing: the room's record is read from a PC's own HALL OF FAME row
    /// (`data/scripts/pc.inc:74-86`), not from him. The port used to invent a
    /// greeting/record dialogue here; M790 removed it.
    #[test]
    fn the_hall_of_fame_room_oaks_script_is_empty() {
        let mut g = game_on("PokemonLeague_HallOfFame", 6, 5);
        // The room is entered once per save (`VAR_TEMP_1`), and the entry row
        // owns the field otherwise — sidestep it the way a revisit does.
        g.vars.set("VAR_TEMP_1", 1);
        g.hall_of_fame = vec![vec![("CHARMANDER".into(), 59)]];
        press(&mut g, GbButton::Up); // face Oak at (6,4)
        press(&mut g, GbButton::A);
        idle_frames(&mut g, 4);
        assert!(g.dialogue.is_none(), "no invented record readout");
        assert!(g.script_run.is_none(), "and no script of his own");
    }

    /// The Hall of Fame room's own entry row (M790): with the record effect in
    /// place the whole scene runs from the ROM's own script —
    /// `PokemonLeague_HallOfFame_EventScript_EnterRoom` walks the player in,
    /// turns Oak and the player, prints his congratulations, plays
    /// `FLDEFF_HALL_OF_FAME_RECORD` on the champion team, then hands over to
    /// `special EnterHallOfFame` (the flag reset, the ribbons, the credits
    /// warp).
    #[test]
    fn the_hall_of_fame_room_scene_runs_from_its_own_script() {
        assert!(
            FireRedGame::map_script_wired("PokemonLeague_HallOfFame", "on_frame"),
            "the room's own OnFrame is wireable now that the record effect exists"
        );
        let mut g = game_on("PokemonLeague_HallOfFame", 5, 12);
        g.party.push(firered_data::Mon::new(&g.pokedex, "PIDGEY", 5, &["TACKLE"]));
        g.defeated_trainers.push("ELITE_FOUR_LORELEI".into());
        // The row starts on the first frame the field is free (`try_run_on_frame`
        // _map_script) and walks the player north eight tiles.
        until_dialogue(&mut g, 300);
        let line = field082_registered_text(&g).unwrap().to_string();
        assert!(line.contains("This floor is the POKéMON HALL OF"), "{line}");
        assert!(line.contains("HALL OF FAMERS!"), "Oak's own speech: {line}");
        field029_drive_until(&mut g, "Hall of Fame speech, delay and original record field effect", |g| g.poke_heal.is_some());
        let h = g.poke_heal.expect("`dofieldeffect FLDEFF_HALL_OF_FAME_RECORD` ran");
        assert_eq!(h.kind, HealEffect::HallOfFame);
        assert_eq!(h.total, 2, "one ball per party member");
        assert_eq!(h.ball_origin(), (117, 60));
        // `waitfieldeffect` holds the script for the effect's whole life; the
        // scene then runs `EventScript_SetDefeatedEliteFourFlagsVars`,
        // `setrespawn`, the fade and `special EnterHallOfFame`, which warps the
        // player back to the League's door for the credits.
        for _ in 0..6000 {
            if g.map.name() != "PokemonLeague_HallOfFame" {
                break;
            }
            if g.hall_of_fame_screen.is_some() {
                mash_frame(&mut g, GbButton::A);
            } else {
                idle_frames(&mut g, 1);
            }
        }
        assert_eq!(
            g.map.name(),
            "IndigoPlateau_Exterior",
            "`special EnterHallOfFame` warped the player out"
        );
        assert!(!g.defeated_trainers.iter().any(|t| t == "ELITE_FOUR_LORELEI"), "the Elite Four were reset");
        assert_eq!(g.last_heal.as_ref().map(|(m, ..)| m.as_str()), Some("PalletTown_PlayersHouse_1F"));
        assert_eq!(g.last_heal_warp.map(), Some("PalletTown"));
        assert_eq!(g.last_heal_warp.coords(), (6, 8));
        assert_eq!(g.continue_game_warp.unwrap().coords(), (6, 8));
        assert!(g.has_flag("FLAG_SYS_GAME_CLEAR"));
        assert_eq!(g.hall_of_fame.len(), 1, "the record is written");
        // The row's own `setvar VAR_TEMP_1, 1` is what stops the scene from
        // running again — but the warp cleared the temp vars on the way in
        // (`ClearTempFieldEventData` clears `TEMP_VARS_START`.., src/event_data.c:49-58),
        // so the proof is that the scene ran to its end at all.
    }

    /// M1065：四间联盟房的入场戏改由数据接管。  玩家被 warp 到的是入场台
    /// (6,12) —— 地图数据里那一格就是 collision=1（`data/layouts/
    /// PokemonLeague_LoreleisRoom/map.bin` 的 0x6a3），走出去的唯一一条路是
    /// `..._OnFrame` → `..._EventScript_EnterRoom` 的
    /// `applymovement LOCALID_PLAYER, Common_Movement_WalkUp5`
    /// （data/scripts/pokemon_league.inc:10-22），脚本走完顺手把入场门关掉。
    /// 这四张图的 map script 整族原本被 `MAP_SCRIPTS_HAND_WRITTEN` 挡着、又没有
    /// 手写替身，于是玩家一进门就动不了（真实游玩里联盟根本进不去）。
    #[test]
    fn the_league_rooms_walk_the_player_in_from_data() {
        for room in [
            "PokemonLeague_LoreleisRoom",
            "PokemonLeague_BrunosRoom",
            "PokemonLeague_AgathasRoom",
            "PokemonLeague_LancesRoom",
        ] {
            assert!(
                FireRedGame::map_script_wired(room, "on_frame"),
                "{room}'s entry row has to be wired"
            );
        }
        let mut g = game_on("PokemonLeague_LoreleisRoom", 6, 12);
        g.enter_map("PokemonLeague_LoreleisRoom", 6, 12);
        // 入场台是墙：玩家自己一步也迈不出去（walk_up 是脚本的强制移动）。
        assert!(g.map.is_blocked(6, 12), "the entry platform blocks walking");
        assert_eq!(g.vars.get("VAR_MAP_SCENE_POKEMON_LEAGUE"), 0);
        idle_frames(&mut g, 600);
        assert_eq!(
            g.actor.tile(),
            (6, 7),
            "the room's own entry scene walked the player five tiles in"
        );
        assert_eq!(
            g.vars.get("VAR_MAP_SCENE_POKEMON_LEAGUE"),
            1,
            "and stamped the room: the row is one-shot"
        );
    }

    /// M1065：白屏把联盟天梯退回起点。  `DoWhiteOut` 的第一件事就是
    /// `RunScriptImmediately(EventScript_ResetEliteFourEnd)`（src/overworld.c:
    /// 251-252）—— 四间房的入场戏各自认 `VAR_MAP_SCENE_POKEMON_LEAGUE` 的下一个
    /// 值，不重置的话输给 AGATHA 之后再回 LORELEI 的房就落在关着的入场台上、
    /// 一步也走不了。
    #[test]
    fn a_whiteout_puts_the_league_ladder_back_to_its_head() {
        let mut g = game_on("PokemonLeague_AgathasRoom", 6, 6);
        g.vars.set("VAR_MAP_SCENE_POKEMON_LEAGUE", 3);
        g.set_flag("FLAG_DEFEATED_LORELEI");
        g.set_flag("FLAG_DEFEATED_BRUNO");
        g.defeated_trainers.push("ELITE_FOUR_LORELEI".into());
        g.last_heal = Some(("IndigoPlateau_PokemonCenter_1F".into(), 13, 12));
        g.last_heal_warp = firered_data::heal_locations::LastHealWarp::from_legacy(g.last_heal.as_ref());
        g.do_whiteout();
        assert!(!g.has_flag("FLAG_DEFEATED_LORELEI"), "the ladder's flags go");
        assert!(!g.has_flag("FLAG_DEFEATED_BRUNO"));
        assert!(
            !g.defeated_trainers.iter().any(|t| t == "ELITE_FOUR_LORELEI"),
            "and the trainer bits with them"
        );
        assert_eq!(g.vars.get("VAR_MAP_SCENE_POKEMON_LEAGUE"), 0);
        // 回到 LORELEI 的房：入场戏重新武装，玩家被带上地板。
        g.enter_map("PokemonLeague_LoreleisRoom", 6, 12);
        idle_frames(&mut g, 600);
        assert_eq!(g.actor.tile(), (6, 7), "the walk back in works again");
        assert_eq!(g.vars.get("VAR_MAP_SCENE_POKEMON_LEAGUE"), 1);
    }

    /// The S.S. ANNE's departure (M792): `fadenewbgm` — the command that kept
    /// `SSAnne_Exterior_OnFrame` out of the runnable set — and the cutscene's
    /// own clock: the 50-frame hold, the hull's slide at 1 px per 5 frames, a
    /// smoke puff every 70 frames, and the art clocks of the wake (two 12-frame
    /// pictures) and a puff (`sSmokeAnim`'s 10/20/20/30 then `ANIMCMD_END`).
    #[test]
    fn ship_departure_changes_only_integer_sprite_x2_not_object_coordinates() {
        let mut g=game_on("SSAnne_Exterior",32,13);
        let i=g.npcs.iter().position(|n|n.sprite_name=="ss_anne").unwrap();
        let slot=g.object_slot_for(ObjectSlotOwner::Npc(i)).unwrap();
        let coords=g.object_coordinates[slot];let px=g.npcs[i].px;let steps=g.total_steps;
        g.start_ss_anne_departure(ScriptEngine::Legacy);
        for _ in 0..250 {
            g.update(&InputState::new());let d=g.ss_anne.task(&g.native_field_tasks).unwrap();
            assert_eq!(g.npcs[i].px,px);assert_eq!(g.object_coordinates[slot].current,coords.current);
            assert_eq!(g.object_coordinates[slot].previous,coords.previous);assert_eq!(g.total_steps,steps);
            assert_eq!(g.npcs[i].sprite_x2,-(d.data[2]/5));
        }
    }

    #[test]
    fn native_subsprite_modes_select_primary_or_child_priority_without_changing_table() {
        for player in [false,true] {
            let mut g=game_on("PalletTown",8,10);let n=g.scene_object("1").unwrap();
            let owner=if player {ObjectSlotOwner::Player}else{ObjectSlotOwner::Npc(n)};
            g.ensure_object_ground_spawn(owner);let slot=g.object_slot_for(owner).unwrap();
            g.object_subsprite_tables[slot]=2;g.set_object_fixed_priority(owner,true,None);
            g.fixed_sprite_priorities[slot].as_mut().unwrap().priority=3;
            for (i,npc) in g.npcs.iter_mut().enumerate(){if player||i!=n {npc.hidden=true;}}
            for (mode,expected) in [(0,3),(1,1),(2,3),(3,1)] {
                g.set_object_subsprite_mode(owner,mode);
                let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::new(0,0,0,0));
                let mut priorities=vec![4;240*160];g.draw_field_sprites_with_priorities(&mut fb,0,0,Some(&mut priorities));
                assert!(priorities.contains(&expected),"player={player} mode={mode}");
                assert_eq!(g.object_subsprite_tables[slot],2);
                if !player {assert_eq!(g.npc_subsprite_geometry(n).is_none(),mode==0);}
            }
            g.rebuild_field_sprites();assert_eq!(g.object_subsprite_modes[slot],1);assert_eq!(g.object_subsprite_tables[slot],0);
        }
        let mut g=game_on("SSAnne_Exterior",32,13);let n=g.npcs.iter().position(|n|n.graphics_id==Some(151)).unwrap();
        let owner=ObjectSlotOwner::Npc(n);g.ensure_object_ground_spawn(owner);
        g.set_object_subsprite_mode(owner,0);assert!(g.npc_subsprite_geometry(n).is_none());
        let (part,_,_)=g.npc_primary_geometry(n).unwrap();assert_eq!((part.width,part.height),(8,8));
        g.set_object_subsprite_mode(owner,2);assert_eq!(g.npc_subsprite_geometry(n).unwrap().0.len(),4);
    }

    #[test]
    fn rope_reads_live_subsprite_mode_and_does_not_write_elevation_table() {
        for mode in 0..4 {
            let mut g=game_on("MtMoon_1F",5,5);g.set_escape_warp("Route4",-1,19,6);
            let owner=ObjectSlotOwner::Player;g.ensure_object_ground_spawn(owner);let slot=g.object_slot_for(owner).unwrap();
            g.set_object_subsprite_mode(owner,mode);g.object_subsprite_tables[slot]=2;
            g.start_rope_task();assert_eq!(g.rope_task.as_ref().unwrap().motion.subsprite,mode);
            for _ in 0..100 {
                g.update(&InputState::new());
                if g.rope_task.as_ref().unwrap().stage==RopeStage::WaitForWarp {break;}
            }
            assert_eq!(g.rope_task.as_ref().unwrap().stage,RopeStage::WaitForWarp);
            assert_eq!(g.object_subsprite_mode(owner),0);assert_eq!(g.object_subsprite_tables[slot],2);
        }
    }

    #[test]
    fn teleport_captures_and_applies_live_subsprite_mode_independently_of_table() {
        for mode in 0..4 {
            let mut g=game_on("PalletTown",8,10);let owner=ObjectSlotOwner::Player;
            g.ensure_object_ground_spawn(owner);let slot=g.object_slot_for(owner).unwrap();
            g.set_object_subsprite_mode(owner,mode);g.object_subsprite_tables[slot]=2;
            g.start_teleport_task();assert_eq!(g.teleport_task.as_ref().unwrap().phase.subsprite,mode);
            g.tick_teleport_task();
            for _ in 0..200 {
                g.tick_teleport_task();let task=g.teleport_task.as_ref().unwrap();
                assert_eq!(g.object_subsprite_mode(owner),task.phase.subsprite);
                assert_eq!(g.object_subsprite_tables[slot],2);
                if task.stage==TeleportStage::WaitForWarp {break;}
            }
            assert_eq!(g.teleport_task.as_ref().unwrap().stage,TeleportStage::WaitForWarp);
            assert_eq!(g.teleport_task.as_ref().unwrap().phase.data[14],0,"departure does not save mode in arrival's slot14");
            g.rebuild_field_sprites();g.player_jump_z=0; // Map load creates a new base-position Sprite.
            let y=g.object_visibility_bounds(owner).position.1;
            g.teleport_task=Some(TeleportTask {stage:TeleportStage::ArrivalWeather,
                phase:firered_data::teleport_phase::PhaseState::arrival_waiting(g.teleport_facing(),1,y,0),initial_y:y});
            g.teleport_weather_palette_state=0;g.set_object_subsprite_mode(owner,mode);
            g.tick_teleport_task();assert_eq!(g.teleport_task.as_ref().unwrap().phase.data[14],i16::from(mode),"capture the live mode after weather wait");
            for _ in 0..200 {g.tick_teleport_task();
                if let Some(t)=g.teleport_task.as_ref(){assert_eq!(g.object_subsprite_mode(owner),t.phase.subsprite);}
                else{break;}
            }
            if mode==0 {
                let t=g.teleport_task.as_ref().expect("native mode0 arrival keeps turning: slot14 cannot equal cardinal1..4");
                assert_eq!(t.phase.data[0],2);assert_eq!(t.phase.y2,0);assert!(t.phase.active);
            }else{assert!(g.teleport_task.is_none());}
            assert_eq!(g.object_subsprite_mode(owner),mode,"arrival restores saved mode");
        }
    }

    #[test]
    fn native_primary_oam_draw_and_bounds_match_town_map_and_seagallop_rom_pixels() {
        let mut g=game_on("PalletTown",8,10);let n=g.scene_object("1").unwrap();let owner=ObjectSlotOwner::Npc(n);
        let slot=g.object_slot_for(owner).unwrap();g.object_subsprite_tables[slot]=0;
        for (id,(ox,oy,w,h),reference) in [(93,(88u32,96u32,32u32,16u32),include_bytes!("../../../../../docs/regression-subsprite-state/town_map.rgba").as_slice()),
            (108,(72,48,64,64),include_bytes!("../../../../../docs/regression-subsprite-state/seagallop.rgba").as_slice())] {
            g.npcs[n].graphics_id=Some(id);g.npcs[n].px=96.0;g.npcs[n].py=96.0;
            g.npcs[n].sprite_x2=0;g.npcs[n].jump_z=0;g.npcs[n].hidden=false;g.npcs[n].active=true;
            g.npcs[n].animation.image=0;
            for hflip in [false,true] {for vflip in [false,true] {
                g.npcs[n].animation.h_flip=hflip;g.npcs[n].animation.v_flip=vflip;
                let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::new(0,0,0,0));
                g.draw_npc(&mut fb,n,0,0);
                assert_eq!(g.field_sprite_draw_bounds(FieldSprite::Npc(n),0,0),(ox,oy,ox+w,oy+h));
                for y in 0..160 {for x in 0..240 {
                    let expected=if x>=ox&&x<ox+w&&y>=oy&&y<oy+h {
                        let sx=if hflip {w-1-(x-ox)}else{x-ox};let sy=if vflip {h-1-(y-oy)}else{y-oy};
                        let at=((sy*w+sx)*4) as usize;
                        Rgba::new(reference[at],reference[at+1],reference[at+2],reference[at+3])
                    }else{Rgba::new(0,0,0,0)};
                    assert_eq!(fb.get_pixel(x,y).unwrap(),expected,"gfx{id} ({x},{y}) flips {hflip}/{vflip}");
                }}
            }}
        }
    }

    #[test]
    fn native_subsprite_table_is_callback_owned_for_all_objects_and_recreated_on_continue() {
        use firered_data::object_ground::Phase;
        for kind in 0..3 {
            let mut g=game_on("PalletTown",8,10);let n=g.scene_object("1").unwrap();
            g.spawn_camera_object();let c=g.camera_event.unwrap();
            let owner=match kind {0=>ObjectSlotOwner::Player,1=>ObjectSlotOwner::Npc(n),_=>ObjectSlotOwner::Camera(c)};
            g.ensure_object_ground_spawn(owner);let slot=g.object_slot_for(owner).unwrap();
            let block=g.map.block_at(8,10)&0x0fff;g.map.set_block(8,10,block|(4<<12));
            g.object_ground[slot].request_begin(false);
            g.run_object_ground_pass(owner,Phase::Begin,(8,10),(8,10));
            assert_eq!(g.object_subsprite_tables[slot],2);
            g.set_object_fixed_priority(owner,true,None);
            g.map.set_block(8,10,block|(3<<12));g.object_ground[slot].request_begin(false);
            g.run_object_ground_pass(owner,Phase::Begin,(8,10),(8,10));
            assert_eq!(g.object_subsprite_tables[slot],2,"fixed flag preserves Sprite table for owner {kind}");
            g.set_object_fixed_priority(owner,false,None);
            assert_eq!(g.object_subsprite_tables[slot],2,"clear does not rewrite Sprite table");
            assert!(g.run_object_ground_pass(owner,Phase::Begin,(8,10),(8,10)).is_none());
            assert_eq!(g.object_subsprite_tables[slot],2,"untriggered callback preserves table");
            g.object_ground[slot].request_finish(false);
            g.run_object_ground_pass(owner,Phase::Finish,(8,10),(8,10));
            assert_eq!(g.object_subsprite_tables[slot],1);
            g.object_ground[slot].request_begin(false);
            g.map.set_block(8,10,block|(4<<12));g.run_object_ground_pass(owner,Phase::Begin,(8,10),(8,10));
            g.set_object_fixed_priority(owner,true,None);assert_eq!(g.object_subsprite_tables[slot],2);
            g.rebuild_field_sprites();assert_eq!(g.object_subsprite_tables[slot],0,"new Sprite does not inherit previous table");
            g.ensure_object_ground_spawn(owner);assert_eq!(g.object_subsprite_tables[slot],0,"fixed reconstructed Sprite stays table0");
        }
        let mut g=game_on("PalletTown",8,10);let n=g.scene_object("1").unwrap();let owner=ObjectSlotOwner::Npc(n);
        g.ensure_object_ground_spawn(owner);let slot=g.object_slot_for(owner).unwrap();
        g.object_subsprite_tables[slot]=2;g.set_object_fixed_priority(owner,true,None);
        let save=SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut restored=game_on("Route1",12,7);restored.load_save(&save);
        let n=restored.npcs.iter().position(|n|n.active&&n.object_map=="PalletTown"&&n.local_id_num==1).unwrap();
        let owner=ObjectSlotOwner::Npc(n);let slot=restored.object_slot_for(owner).unwrap();
        assert_eq!(restored.object_subsprite_tables[slot],0);restored.ensure_object_ground_spawn(owner);
        assert_eq!(restored.object_subsprite_tables[slot],0,"Continue preserves Object flag, recreates Sprite field");
    }

    #[test]
    fn native_subsprite_npc_draw_uses_cached_table_even_with_fixed_parent_priority() {
        let mut g=game_on("PalletTown",8,10);let n=g.scene_object("1").unwrap();let owner=ObjectSlotOwner::Npc(n);
        g.ensure_object_ground_spawn(owner);let slot=g.object_slot_for(owner).unwrap();
        g.object_subsprite_tables[slot]=2;g.set_object_fixed_priority(owner,true,None);
        g.fixed_sprite_priorities[slot].as_mut().unwrap().priority=3;
        // A native SUBSPRITES_ON child uses its own priority, not the parent's.
        let (parts,_,_)=g.npc_subsprite_geometry(n).unwrap();assert!(parts.iter().all(|p|p.priority==1));
        let mut layer=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::new(0,0,0,0));
        let mut priorities=vec![4;240*160];g.draw_field_sprites_with_priorities(&mut layer,0,0,Some(&mut priorities));
        assert!(priorities.contains(&1),"cached priority1 body actually reaches the renderer");
        g.object_subsprite_tables[slot]=1;
        let (parts,_,_)=g.npc_subsprite_geometry(n).unwrap();assert!(parts.iter().all(|p|p.priority==2));
    }

    #[test]
    fn native_ship_bounds_preserve_all_subsprite_pixels_and_priorities() {
        let mut g=game_on("SSAnne_Exterior",32,13);
        let i=g.npcs.iter().position(|n|n.sprite_name=="ss_anne").unwrap();
        g.npcs[i].active=true;g.npcs[i].hidden=false;
        let cam_x=g.camera.position.x.round() as i32;let cam_y=g.camera.position.y.round() as i32;
        for drift in [0,-24,24] {for hflip in [false,true] {for vflip in [false,true] {
            g.npcs[i].sprite_x2=drift;g.npcs[i].animation.h_flip=hflip;g.npcs[i].animation.v_flip=vflip;
            let new_layer=||FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::new(0,0,0,0));
            let mut bounded=new_layer();let mut complete=new_layer();let mut bp=vec![4;240*160];let mut cp=bp.clone();
            g.draw_field_sprite_regions(&mut bounded,cam_x,cam_y,Some(&mut bp),true);
            g.draw_field_sprite_regions(&mut complete,cam_x,cam_y,Some(&mut cp),false);
            for y in 0..160 {for x in 0..240 {assert_eq!(bounded.get_pixel(x,y),complete.get_pixel(x,y),"drift={drift}, flips={hflip}/{vflip}");}}
            assert_eq!(bp,cp);
            let mut ship=new_layer();g.draw_npc(&mut ship,i,cam_x,cam_y);
            let opaque=(0..160).flat_map(|y|(0..240).map(move |x|(x,y))).filter(|(x,y)|ship.get_pixel(*x,*y).unwrap().a!=0).count();
            assert!(opaque>1000,"compound ship has a full body, not the old truncated fragment: {opaque}");
        }}}
    }

    #[test]
    fn the_ss_anne_departs_on_its_own_clock() {
        let mut g = game_on("PalletTown", 4, 8);
        // `fadenewbgm MUS_SURF`: the song actually changes, so it fades out and
        // the new one starts (src/overworld.c:1096-1101). A second call for the
        // song already playing is a no-op (`currentMusic != newMusic`, :1099).
        g.play_special_map_music();
        idle_frames(&mut g,1);
        let before = g.sfx.current_bgm();
        g.run_stmt_stub("fadenewbgm", vec!["MUS_SURF"]);
        assert_ne!(g.sfx.current_bgm(), before, "transition clears current map music");
        assert!(!g.sfx.map_music_stopped());
        pump_frames(&mut g,129);
        assert_eq!(
            g.sfx.current_bgm(),
            firered_data::sfx::id_of("MUS_SURF"),
            "…to the one the script named"
        );
        let surge = g.sfx.current_bgm();
        g.run_stmt_stub("fadenewbgm", vec!["MUS_SURF"]);
        assert_eq!(g.sfx.current_bgm(), surge, "the same song does not restart");

        let mut g = game_on("SSAnne_Exterior", 32, 13);
        // Declared stopped caller for this task-clock fixture. The actual
        // special/waitstate handoff is covered for both script engines.
        g.start_ss_anne_departure(ScriptEngine::Legacy);
        assert!(g.ss_anne.task(&g.native_field_tasks).is_some(), "the task is up");
        g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: "SSAnne_Exterior_OnFrame".to_string(),
            owner: None,
            frames: vec![("SSAnne_Exterior_ExitSSAnne".to_string(), 0)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::SsAnne,
            delay: 0,
        });
        let mut input = InputState::new();
        let mut slide_first = None;
        for i in 0..200 {
            input.begin_frame();
            g.update(&input);
            if slide_first.is_none() {
                if let Some(d) = g.ss_anne.task(&g.native_field_tasks) {
                    if d.data[2] > 0 {
                        slide_first = Some(i);
                    }
                }
            }
            if slide_first.is_some() {
                break;
            }
        }
        assert_eq!(slide_first, Some(50), "the 50-frame hold runs first");
        assert!(g.script_run.is_some(), "the script is still parked");
        // Ten frames into the slide the hull is 2 px along (`data[2] / 5`).
        for _ in 0..9 {
            input.begin_frame();
            g.update(&input);
        }
        let d = g.ss_anne.task(&g.native_field_tasks).expect("sliding");
        assert_eq!(d.data[2], 10);
        assert_eq!(f32::from(-(d.data[2]/5)), -2.0, "one pixel per five frames");
        assert_eq!(g.ss_anne_sprites[0].x2(), 1, "the wake drifts 1 px per 6 frames");
        assert_eq!(g.ss_anne_sprites.len(), 1, "only the wake; first puff is at slide frame 70");

        // Image callbacks are compared frame by frame against the original C
        // interpreter in ss_anne_scene::tests.
        // …and the tail: forty frames after the second horn the task is gone
        // and the script's `waitstate` resumes (`ScriptContext_Enable`, :138).
        for _ in 0..1400 {
            input.begin_frame();
            g.update(&input);
            if g.ss_anne.task(&g.native_field_tasks).is_none() {
                break;
            }
        }
        assert!(g.ss_anne.task(&g.native_field_tasks).is_none(), "the task ends");
        for _ in 0..4 {
            input.begin_frame();
            g.update(&input);
        }
        assert!(g.script_run.is_none() || g.script_run.as_ref().is_some_and(|r| r.wait != ScriptWait::SsAnne),
                "the script resumed");
    }

    /// Trainer AI picks the scored best move instead of the first slot.
    ///
    /// The two moves are chosen so the *scores* differ, not the draw: a
    /// GROUND target makes the Electric move immune, which
    /// `BattleAI_CheckBadMove` bills (`AI_CheckBadMove`'s `AI_EFFECTIVENESS_x0`
    /// arm, data/battle_ai_scripts.s) — 90 against the flat 100. With the
    /// flags at 0 (what a *wild* mon carries) both stay at 100 and the pick is
    /// a draw, which is why the flags are seeded here.
    #[test]
    fn trainer_ai_picks_better_move() {
        let mut g = game_on("Route1", 10, 6);
        g.pending_encounter = Some(("PIDGEY".to_string(), 5));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        // Two moves, the immune one first: the scored one has to win it.
        if let Some(b) = g.battle.as_mut() {
            b.debug_set_ai_flags(1); // CHECK_BAD_MOVE
            b.player.type_ids = vec![g.pokedex.type_id("TYPE_GROUND").unwrap()];
            b.enemy.moves = vec![
                ("THUNDER_SHOCK".to_string(), 30),
                ("TACKLE".to_string(), 35),
            ];
        }
        // The scores really differ now: the immune slot loses ten.
        {
            let d = firered_data::pokedex::Pokedex::load();
            let c = firered_data::TypeChart::load();
            let scores = g.battle.as_mut().unwrap().debug_ai_scores(&d, &c);
            assert_eq!(
                scores,
                vec![("THUNDER_SHOCK".to_string(), 90), ("TACKLE".to_string(), 100)],
                "the immune move is billed ten: {scores:?}"
            );
        }
        // Observe the chosen move via the turn message.
        choose_move(&mut g, 0);
        let mut saw_tackle = false;
        // 1200: the first turn's own chain runs before the foe's second one
        // (`waitanimation`, M867) and each line holds the script's own
        // `B_WAIT_TIME_LONG` (M1014).
        for i in 0..1200 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if let Some(b) = g.battle.as_ref() {
                assert!(
                    !b.message.iter().any(|m| m.contains("THUNDER_SHOCK")),
                    "the immune move must not be drawn: {:?}",
                    b.message
                );
                if b.message.iter().any(|m| m.contains("TACKLE")) {
                    saw_tackle = true;
                }
            }
            if g.battle.is_none() {
                break;
            }
        }
        assert!(saw_tackle, "AI must prefer TACKLE over SPLASH");
    }

    /// Pokédex: encounters record seen; captures record caught; the menu
    /// page shows counts; save/load keeps them.
    #[test]
    fn pokedex_seen_caught_and_menu() {
        let mut g = game_on("Route1", 10, 6);
        g.set_flag("FLAG_SYS_POKEDEX_GET"); // dex unlocked in tests
        g.party = vec![Mon::new(&g.pokedex, "MEWTWO", 50, &["PSYCHIC"])];
        g.pending_encounter = Some(("PIDGEY".to_string(), 4));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        march_to_menu(&mut g);
        assert!(g.dex_seen.contains(&"PIDGEY".to_string()), "wild seen");
        run_battle_to_completion(&mut g);
        field029_wait_until(&mut g, "Pidgey battle field return", |g| g.field_fade_in.is_none());
        // Register caught through the real ball, dex and nickname commands.
        // The existing field/dex callbacks must survive both battle exits.
        g.bag.add("MASTER_BALL", 1);
        g.pending_encounter = Some(("RATTATA".to_string(), 2));
        g.update(&InputState::new());
        pump_encounter(&mut g);
        battle_bag_use(&mut g, "MASTER_BALL");
        caught_naming_wait_for_choice(&mut g);
        capture060_key(&mut g, GbButton::B);
        caught_naming_wait(&mut g, |g| g.battle.is_none());
        assert_eq!(g.battle_outcome, 7);
        field029_wait_until(&mut g, "Rattata battle field return", |g| g.field_fade_in.is_none());
        assert!(g.dex_caught.contains(&"RATTATA".to_string()));
        assert!(g.party.iter().any(|mon| mon.species == "RATTATA"));
        dex_ui_open(&mut g);
        assert_eq!(dex_ui_state(&g)["main"], "Top", "dex page must open");
        // Save keeps the records.
        let save = g.to_save();
        let mut g2 = FireRedGame::new("Route1").unwrap();
        g2.load_save(&save);
        assert!(g2.dex_seen.contains(&"PIDGEY".to_string()));
        assert!(g2.dex_caught.contains(&"RATTATA".to_string()));
    }

    /// Dex detail: the caught entry shows its category + description text.
    #[test]
    fn dex_detail_shows_entry_text() {
        let mut g = game_on("Route1", 12, 6);
        g.set_flag("FLAG_SYS_POKEDEX_GET"); // dex unlocked in tests
        g.dex_catch("CHARMANDER");
        g.battle = None;
        dex_ui_open(&mut g);
        assert_eq!(dex_ui_state(&g)["main"], "Top");
        // The ▶ is already on NUMERICAL MODE (M659): A opens the list, A again
        // the entry's detail page.
        dex_ui_key(&mut g, GbButton::A, "Numerical", 6);
        // The list is the Kanto dex in numerical order (M667), so the ▶
        // walks to CHARMANDER's row (#4) before A opens its page.
        for _ in 0..3 {
            dex_ui_key(&mut g, GbButton::Down, "Numerical", 6);
        }
        dex_ui_key(&mut g, GbButton::A, "Mon", 5);
        assert_eq!(dex_ui_state(&g)["species"], 4);
        // Back to the dex list.
        dex_ui_key(&mut g, GbButton::B, "Numerical", 6);
        assert_eq!(dex_ui_state(&g)["main"], "Numerical");
        // The entries table has real FR text for this species.
        let e = g.dex_entries.get("CHARMELEON").expect("entry");
        assert!(e.category == "FLAME");
        assert!(e.desc.contains("tail"));
        // Size rows (height/weight imported from pokedex_entries.h).
        let bulb = g.dex_entries.get("BULBASAUR").expect("entry");
        assert_eq!(bulb.height, 7);
        assert_eq!(bulb.weight, 69);
        assert_eq!(bulb.height_imperial(), "0\\'08\\\"");
    }

    /// The mon page draws the footprint where the source puts it — window
    /// (88,40), screen (104,64), 16x16 (`DexScreen_DrawMonFootprint`, M668) —
    /// and only for a species that has been caught.
    #[test]
    fn dex_detail_draws_footprint() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("Route1", 12, 6);
        g.set_flag("FLAG_SYS_POKEDEX_GET"); // dex unlocked in tests
        g.dex_catch("CHARMANDER");
        g.battle = None;
        dex_ui_open(&mut g);
        // NUMERICAL MODE's list, then CHARMANDER's row (#4) — M667's order.
        dex_ui_key(&mut g, GbButton::A, "Numerical", 6);
        for _ in 0..3 {
            dex_ui_key(&mut g, GbButton::Down, "Numerical", 6);
        }
        dex_ui_key(&mut g, GbButton::A, "Mon", 5);
        assert_eq!(dex_ui_state(&g)["species"], 4);
        let mut fb = FrameBuffer::new(
            RenderConfig::new(GBA_SCREEN_WIDTH, GBA_SCREEN_HEIGHT),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        let black = |x: u32, y: u32| -> bool {
            let i = (y * GBA_SCREEN_WIDTH + x) as usize * 4;
            fb.data[i..i + 4] == [0, 0, 0, 255]
        };
        let mut ink = 0u32;
        for y in 64..80 {
            for x in 104..120 {
                if black(x, y) {
                    ink += 1;
                }
            }
        }
        assert!(ink > 0, "footprint pixels drawn (ink={})", ink);
        // The panel's divider (`DexScreen_DexPageZoomEffectFrame(3, 6)`'s
        // divY 11): the dark line is at y 89-90 from x 3 out to 236, the
        // panel's own two-pixel light border on either side of it.
        for x in [3, 60, 120, 236] {
            let i = (89 * GBA_SCREEN_WIDTH + x) as usize * 4;
            assert_eq!(
                fb.data[i..i + 4],
                [123, 99, 57, 255],
                "the panel divider at x {x}"
            );
        }
        // And the `{NO}` + number row the stats window prints at (16,32).
        let no_ink = (32..44)
            .flat_map(|y| (16..24).map(move |x| (x, y)))
            .filter(|(x, y)| black(*x, *y))
            .count();
        assert!(no_ink > 0, "the NO ligature's ink ({no_ink} px)");
        for (x, want) in [(0u32, [231, 222, 198, 255]), (1, [198, 181, 140, 255])] {
            let i = (89 * GBA_SCREEN_WIDTH + x) as usize * 4;
            assert_eq!(fb.data[i..i + 4], want, "the panel's edge at x {x}");
        }
    }

    /// M338: the UNOWN dex detail renders the letter front sprite
    /// (unown_front) on the blank right half.
    #[test]
    fn unown_dex_detail_renders_front() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("Route1", 12, 6);
        g.set_flag("FLAG_SYS_POKEDEX_GET");
        g.dex_catch("UNOWN");
        g.battle = None;
        g.national_dex_magic = 0xB9;
        g.vars.set("VAR_NATIONAL_DEX", 0x6258);
        g.set_flag("FLAG_SYS_NATIONAL_DEX");
        // National #201 is reached through the genuine National row and
        // cursor, rather than injecting the obsolete StartMenu page state.
        dex_ui_open(&mut g);
        dex_ui_numerical_detail(&mut g, "UNOWN");
        let mut fb = FrameBuffer::new(
            RenderConfig::new(GBA_SCREEN_WIDTH, GBA_SCREEN_HEIGHT),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        // The front sprite's own 64x64 window at (152,24) carries coloured
        // pixels (the mon page draws the pic at full size, M668).
        let mut colored = 0u32;
        for y in 24..88 {
            for x in 152..216 {
                let i = (y * GBA_SCREEN_WIDTH + x) as usize * 4;
                let px = &fb.data[i..i + 4];
                if px != [0, 0, 0, 255] && px != [0xF8, 0xF8, 0xF8, 255] {
                    colored += 1;
                }
            }
        }
        assert!(colored > 64, "front sprite drawn ({colored} px)");
    }


    /// BAG pocket tabs filter the list and remap the cursor to real slot
    /// indices (decomp bag pocket cursor at gSaveBlock1Ptr->bagPocket).
    #[test]
    fn bag_tabs_filter_and_remap() {
        let mut g = game_on("Route1", 12, 6);
        g.bag = firered_data::Bag::default();
        for (name, count) in [("POTION", 3), ("REPEL", 2), ("POKE_BALL", 5),
                              ("TM01", 1), ("CHERI_BERRY", 4), ("SILPH_SCOPE", 1)] {
            assert!(g.bag.add(name, count));
        }
        field_bag_root(&mut g);
        let rows = field_bag_state(&g)["resources"]["published_bag"]["rows"].clone();
        let potion = g.items.index_of("POTION").unwrap();
        let repel = g.items.index_of("REPEL").unwrap();
        assert_eq!(rows, serde_json::json!([[potion, 3], [repel, 2]]));
        press(&mut g, GbButton::Down);
        press(&mut g, GbButton::A);
        tm_field_wait(&mut g, "REPEL context task", |g| field_bag_state(g)["field_bag"]["panel"] == "Context");
        field_bag_choice(&mut g, "USE");
        tm_field_wait(&mut g, "repel sound and effect", |g| field_bag_state(g)["task"] == "BagWaitMessage");
        assert_eq!(g.repel_steps, 100, "REPEL consumed through pocket cursor");
        assert_eq!(g.bag.count("REPEL"), 1);
        assert_eq!(g.bag.count("POTION"), 3, "POTION untouched");
        tm_field_wait(&mut g, "repel message acknowledgement", |g| field_bag_state(g)["resources"]["printer"]["state"] == "Wait");
        press(&mut g, GbButton::A);
        tm_field_wait(&mut g, "repel printer finished", |g| field_bag_state(g)["resources"]["printer"]["active"] == false);
        press(&mut g, GbButton::A);
        field_bag_ready(&mut g);
        field_bag_select(&mut g, "POKE_BALL");
        assert_eq!(field_bag_state(&g)["bag_pocket"], 2);
        assert_eq!(field_bag_state(&g)["field_bag"]["choices"], serde_json::json!(["GIVE", "TOSS", "CANCEL"]));
        press(&mut g, GbButton::B);
        field_bag_ready(&mut g);
        assert_eq!(g.bag.count("POKE_BALL"), 5);
        field_bag_pocket(&mut g, 0);
        press(&mut g, GbButton::Left);
        field_bag_ready(&mut g);
        assert_eq!(field_bag_state(&g)["bag_pocket"], 0, "native pockets do not wrap");
        field_bag_select(&mut g, "TM_CASE");
        field_bag_choice(&mut g, "OPEN");
        tm_field_ready(&mut g);
        assert_eq!(g.bag.count("TM01"), 1);
        press(&mut g, GbButton::B);
        field_bag_ready(&mut g);
        field_bag_select(&mut g, "BERRY_POUCH");
        field_bag_choice(&mut g, "OPEN");
        tm_field_wait(&mut g, "berry list", |g| g.pouch.is_some() && g.native_field_bag_yields());
        assert_eq!(PouchMenu::rows(&g.bag, &g.items)[0].0, "CHERI_BERRY");
        assert_eq!(g.bag.count("CHERI_BERRY"), 4);
    }

    /// RUNNING SHOES: the Pewter aide hands them over once; afterwards
    /// holding B runs at double speed (FRLG FLAG_SYS_B_DASH).
    #[test]
    fn running_shoes_aide_then_dash() {
        let mut g = game_on("PewterCity", 45, 20);
        // The aide turns up once BROCK has fallen (M568: PewterCity_Gym/
        // scripts.inc:18 clears his flag).
        g.defeated_trainers.push("LEADER_BROCK".into());
        g.clear_flag("FLAG_HIDE_PEWTER_CITY_RUNNING_SHOES_GUY");
        g.enter_map("PewterCity", 45, 20);
        press(&mut g, GbButton::Right); // face the aide at (46,20)
        press(&mut g, GbButton::A);
        // The handover is the aide's own script by now (M751): the exclamation,
        // his walk over, three boxes, the key-item fanfare, his walk off and
        // `setflag FLAG_SYS_B_DASH` — the shoes land at the *end* of it.
        drive_scene(&mut g, 4000);
        assert!(g.running_shoes, "aide gives the shoes");
        assert!(
            !on_field(&g).any(|n| n.sprite_name == "scientist" && n.tile() == (46, 20)),
            "aide gone after the handover"
        );
        let save = g.to_save();
        let mut g2 = FireRedGame::new("PewterCity").unwrap();
        g2.load_save(&save);
        assert!(g2.running_shoes, "shoes persist");
        assert!(
            !on_field(&g2).any(|n| n.sprite_name == "scientist" && n.tile() == (46, 20)),
            "aide not re-spawned"
        );
        // Dash: hold B + Right — running shoes are MOVE_SPEED_FAST_1
        // (2px/frame: 16 frames = 2 tiles); walking is MOVE_SPEED_NORMAL
        // (1px/frame: 16 frames = 1 tile).
        let mut g3 = FireRedGame::new("PalletTown").unwrap();
        g3.load_save(&save);
        g3.teleport(4, 8);
        let mut input = InputState::new();
        input.begin_frame();
        input.press(GbButton::Right);
        input.press(GbButton::B);
        for _ in 0..16 {
            input.begin_frame();
            g3.update(&input);
        }
        assert!(g3.actor.tile().0 == 6, "dash got {} (16 frames)", g3.actor.tile().0);
        let mut g4 = FireRedGame::new("PalletTown").unwrap();
        g4.teleport(4, 8);
        let mut input4 = InputState::new();
        input4.begin_frame();
        input4.press(GbButton::Right);
        for _ in 0..16 {
            input4.begin_frame();
            g4.update(&input4);
        }
        assert!(g4.actor.tile().0 == 5, "walk got {} (16 frames)", g4.actor.tile().0);
    }

    /// OPTION menu: TEXT SPEED and BATTLE ANIM adjust from the start menu,
    /// persist in the save, and take effect (typewriter speed + battle
    /// animation tick).
    #[test]
    fn option_menu_adjusts_speed_and_anim() {
        let mut g = game_on("Route1", 12, 6);
        open_option_menu(&mut g);
        assert!(matches!(
            g.menu.as_ref().unwrap().state,
            crate::battle::MenuState::Option
        ));
        // Row 0 = TEXT SPEED: Right once -> FAST (2).
        press(&mut g, GbButton::Right);
        assert_eq!(g.text_speed, 2, "FAST applied");
        // Row 1 = BATTLE ANIM: Down, Right -> OFF.
        press(&mut g, GbButton::Down);
        press(&mut g, GbButton::Right);
        assert!(!g.battle_anim, "battle anim off");
        // Persist across save/load.
        let save = g.to_save();
        let mut g2 = FireRedGame::new("Route1").unwrap();
        g2.load_save(&save);
        assert_eq!(g2.text_speed, 2);
        assert!(!g2.battle_anim);
        // Typewriter effect: at FAST (sTextSpeedFrameDelays[FAST] = 1) the
        // dialogue reveals one character per frame, the first on the
        // printer's own first run — and that run only comes once the box has
        // reached the screen, `FIELD_BOX_DRAW_FRAMES` frames after it opened
        // (docs/regression-m895 for the first glyph's beat, m896 for the
        // box's own arrival).
        g2.dialogue = Some(Dialogue::new("ABCD"));
        let mut input = InputState::new();
        for _ in 0..FIELD_BOX_DRAW_FRAMES {
            input.begin_frame();
            g2.update(&input);
        }
        assert_eq!(
            g2.dialogue.as_ref().unwrap().revealed,
            0,
            "the box is still drawing, {FIELD_BOX_DRAW_FRAMES} frames in"
        );
        input.begin_frame();
        g2.update(&input);
        assert_eq!(g2.dialogue.as_ref().unwrap().revealed, 1, "fast typing");
        for _ in 0..3 {
            input.begin_frame();
            g2.update(&input);
        }
        assert_eq!(g2.dialogue.as_ref().unwrap().revealed, 4, "page complete");
        // Use the saved option through an actual battle turn. The old test
        // injected a retired dash timer while the encounter still owned CB2.
        press(&mut g2, GbButton::A);
        g2.pending_encounter = Some(("PIDGEY".to_string(), 5));
        g2.update(&InputState::new());
        pump_encounter(&mut g2);
        assert!(g2.battle.as_ref().is_some_and(|b| !b.anim_on), "battle inherits saved animation setting");
        march_to_menu(&mut g2);
        let pp = g2.battle.as_ref().unwrap().player.moves[0].1;
        assert!(choose_move(&mut g2, 0));
        let mut returned = false;
        for _ in 0..2000 {
            let battle = g2.battle.as_ref().expect("one SCRATCH turn leaves both combatants alive");
            assert!(battle.move_anim.is_none(), "BATTLE SCENE OFF skips move animation");
            if battle.debug_phase_is_menu() {
                assert_eq!(battle.player.moves[0].1, pp - 1, "ordinary move still executes");
                returned = true;
                break;
            }
            mash_frame(&mut g2, GbButton::A);
        }
        assert!(returned, "the animation-disabled turn returns to the action menu");
    }

    #[test]
    fn battle_style_option_commits_after_fade_and_survives_save_load_and_reopen() {
        for close in [GbButton::A, GbButton::B] {
            let mut g = game_on("Route1", 12, 6);
            assert!(!g.battle_style_set);
            open_option_menu(&mut g);
            press(&mut g, GbButton::Down);
            press(&mut g, GbButton::Down);
            press(&mut g, GbButton::Right);
            assert!(g.menu.as_ref().unwrap().battle_style_set);
            press(&mut g, GbButton::Down);
            press(&mut g, GbButton::Right);
            assert!(g.menu.as_ref().unwrap().sound_stereo);
            assert!(!g.to_save().sound_stereo);
            assert!(!g.battle_style_set, "preview is not committed");
            assert!(!g.to_save().battle_style_set);
            press(&mut g, close);
            for _ in 0..40 {
                assert!(!g.battle_style_set, "wait for CloseAndSaveOptionMenu");
                if g.menu.as_ref().unwrap().option_close_state() == 5 { break; }
                idle_frames(&mut g, 1);
            }
            assert_eq!(g.menu.as_ref().unwrap().option_close_state(), 5);
            idle_frames(&mut g, 1);
            assert!(g.battle_style_set);
            assert_eq!(g.menu.as_ref().unwrap().state, crate::battle::MenuState::Root);
            let json = serde_json::to_string(&g.to_save()).unwrap();
            let save: SaveState = serde_json::from_str(&json).unwrap();
            assert!(save.battle_style_set);
            assert!(save.sound_stereo);
            let mut restored = FireRedGame::new("Route1").unwrap();
            restored.load_save(&save);
            assert!(restored.battle_style_set);
            open_option_menu(&mut restored);
            assert!(restored.menu.as_ref().unwrap().battle_style_set, "reopened SET");
            assert!(restored.menu.as_ref().unwrap().sound_stereo, "reopened STEREO");
            press(&mut restored, GbButton::B);
            idle_frames(&mut restored, 40);
            press(&mut restored, GbButton::B);
            restored.party = vec![Mon::new(&restored.pokedex, "CHARMANDER", 30, &["TACKLE"])];
            restored.start_trainer_battle("BUG_CATCHER_RICK");
            assert!(restored.battle.as_ref().unwrap().battle_style_set, "actual trainer admission reads the save option");

            let mut old: serde_json::Value = serde_json::from_str(&json).unwrap();
            old.as_object_mut().unwrap().remove("battle_style_set");
            old.as_object_mut().unwrap().remove("sound_stereo");
            let old: SaveState = serde_json::from_value(old).unwrap();
            assert!(!old.battle_style_set, "old saves default to SHIFT");
            let mut legacy = FireRedGame::new("Route1").unwrap();
            legacy.load_save(&old);
            assert!(!legacy.new_start_menu().battle_style_set);
            assert!(!legacy.new_start_menu().sound_stereo);
        }
    }

    #[test]
    fn wild_pay_day_pays_the_amulet_coin_bonus_once_and_saves_it() {
        let mut g = game_on("Route1",10,6);
        let mut mon = Mon::new(&g.pokedex,"MEOWTH",50,&["PAY_DAY"]);
        mon.ot_id = g.trainer_id;
        mon.held_item = Some("AMULET_COIN".into());
        g.party = vec![mon];
        g.battle_anim = false;
        g.money = 999_700;
        g.pending_encounter = Some(("RATTATA".into(),2));
        g.update(&InputState::new());
        pump_encounter(&mut g);
        march_to_menu(&mut g);
        assert!(choose_move(&mut g,0));
        let mut scattered = false;
        let mut collected = false;
        for _ in 0..12_000 {
            let Some(battle) = &g.battle else { break; };
            let text = battle.message.join(" ");
            scattered |= text.trim_end() == "Coins scattered everywhere!";
            if text.contains("picked up") {
                assert!(scattered && text.contains("¥500!"), "{text}");
                assert_eq!(g.money,999_999);
                collected = true;
            }
            story_battle_step(&mut g);
        }
        assert!(g.battle.is_none() && collected);
        assert_eq!(g.battle_outcome,crate::battle::BattleOutcome::Won.code());
        let save = g.to_save();
        let mut reloaded = game_on("PalletTown",9,10);
        reloaded.load_save(&save);
        assert_eq!(reloaded.money,999_999);
        assert_eq!(reloaded.party[0].held_item.as_deref(),Some("AMULET_COIN"));
    }

    #[test]
    fn trainer_tower_single_admission_keeps_battle_style_and_class_for_shift_text() {
        use firered_data::trainer_tower as tt;
        for style in [false, true] {
            let mut g = game_on("TrainerTower_1F", 14, 13);
            g.battle_style_set = style;
            g.tower = Some(tt::TowerChallenge::start(tt::CHALLENGE_SINGLE));
            g.start_tower_battle(0);
            let b = g.battle.as_ref().expect("single tower battle");
            assert_eq!(b.battle_style_set, style);
            let set = tt::floor_set(tt::CHALLENGE_SINGLE, 1).unwrap();
            let trainer = &set.trainers[0];
            let class = tt::trainer_appearance(&trainer.class).unwrap();
            assert_eq!(b.trainer_name, format!("{} {}", class.class_display, trainer.name));
            assert_eq!(b.trainer_name_only, trainer.name);
        }
    }

    /// `ReadKeys` (src/main.c:294-327): a key fires on its press frame, then
    /// again after `keyRepeatStartDelay` = 40 frames of a steady hold and
    /// every `keyRepeatContinueDelay` = 5 after that. The OPTION screen's row
    /// walk and the naming keyboard's cursor both ride exactly this.
    #[test]
    fn key_repeat_uses_the_roms_40_and_5_frame_delays() {
        init_keys();
        let mut input = InputState::new();
        let mut fires = Vec::new();
        for frame in 0..120 {
            input.begin_frame();
            if frame == 0 {
                input.press(GbButton::Down);
            }
            read_keys(&input);
            if joy_rept(GbButton::Down) {
                fires.push(frame);
            }
        }
        assert_eq!(
            fires,
            vec![0, 40, 45, 50, 55, 60, 65, 70, 75, 80, 85, 90, 95, 100, 105, 110, 115],
            "press, then 40, then every 5"
        );
        // `NamingScreen_Init` drops the start delay to 16 (src/naming_screen.c:497)
        // and never restores its copy, so a game that has named anything
        // repeats early for the rest of the session — measured off the ROM:
        // holding DOWN in the OPTION screen for 30/40/45/50/60/62/80 frames
        // walks 4/6/7/8/10/11/14 rows, which fits only start delay 16.
        init_keys();
        assert_eq!(key_repeat_start_delay(), 40);
        let _entry = NameEntry::new(false);
        assert_eq!(key_repeat_start_delay(), 16, "the naming screen's own poke");
        let mut input = InputState::new();
        let mut fires = Vec::new();
        for frame in 0..40 {
            input.begin_frame();
            if frame == 0 {
                input.press(GbButton::Down);
            }
            read_keys(&input);
            if joy_rept(GbButton::Down) {
                fires.push(frame);
            }
        }
        assert_eq!(fires, vec![0, 16, 21, 26, 31, 36], "press, then 16, then every 5");
        init_keys();
        assert_eq!(key_repeat_start_delay(), 40);
        // A second key or a release restarts the counter.
        init_keys();
        let mut input = InputState::new();
        input.begin_frame();
        input.press(GbButton::Down);
        read_keys(&input);
        assert!(joy_rept(GbButton::Down));
        for _ in 0..20 {
            input.begin_frame();
            read_keys(&input);
        }
        input.begin_frame();
        input.press(GbButton::A);
        read_keys(&input);
        assert!(joy_rept(GbButton::A));
        assert!(!joy_rept(GbButton::Down), "the held key did not repeat");
        for frame in 0..39 {
            input.begin_frame();
            read_keys(&input);
            assert!(!joy_rept(GbButton::Down), "restarted counter, frame {frame}");
        }
        input.begin_frame();
        read_keys(&input);
        assert!(joy_rept(GbButton::Down), "40 frames after the change");
    }

    /// Holding a direction walks the OPTION screen's rows: press, then one row
    /// per repeat (`JOY_REPT` in `OptionMenu_ProcessInput`, :415-451).
    #[test]
    fn held_dpad_walks_the_option_rows() {
        init_keys();
        let mut g = game_on("Route1", 12, 6);
        open_option_menu(&mut g);
        let mut input = InputState::new();
        input.begin_frame();
        input.press(GbButton::Down);
        for _ in 0..45 {
            g.update(&input);
        }
        assert_eq!(
            g.menu.as_ref().map(|m| m.option_row()),
            Some(2),
            "press + one repeat at frame 40"
        );
        for _ in 0..5 {
            g.update(&input);
        }
        assert_eq!(g.menu.as_ref().map(|m| m.option_row()), Some(3), "next repeat");
        init_keys();
    }

    /// The software palette fade's numbers are the ROM's own
    /// (docs/regression-m640): a white palette entry through `y` = 16, 14, …,
    /// 0 reads 0, 24, 57, 90, 123, 156, 189, 222, 255 on screen —
    /// `BlendPalette`'s 5-bit *signed* blend (`c - ceil(c * y / 16)`) and then
    /// the GBA's own 5-bit expansion. `BeginNormalPaletteFade`'s `deltaY` of 2
    /// is what carries `y` through those values.
    #[test]
    fn the_palette_fade_matches_the_roms_frames() {
        use dotzuki_engine::render::{FrameBuffer, Rgba};
        let mut seen = Vec::new();
        for y in [16, 14, 12, 10, 8, 6, 4, 2, 0] {
            let cfg = dotzuki_engine::render_config::RenderConfig::new(240, 160);
            let mut fb = FrameBuffer::new(cfg, Rgba::rgb(255, 255, 255));
            apply_black_fade(&mut fb, y);
            seen.push(fb.get_pixel(0, 0).map(|c| c.r));
        }
        assert_eq!(
            seen,
            vec![
                Some(0),
                Some(24),
                Some(57),
                Some(90),
                Some(123),
                Some(156),
                Some(189),
                Some(222),
                Some(255)
            ],
            "y = 16, 14, 12, 10, 8, 6, 4, 2, 0"
        );
        assert_eq!(PaletteFade::begin(16, 0).y(), 16);
    }

    /// M1006: the brightness registers' own walk (`BLDCNT_EFFECT_LIGHTEN` /
    /// `_DARKEN` with a per-scanline `BLDY`), which is not the palette walk
    /// above: the register mixes the palette's colour **expanded to eight
    /// bits** (`(v << 3) | (v >> 2)`) and the frame lands back in 5-bit
    /// buckets. Every number here is a pixel off the ROM's own transition
    /// frames (docs/regression-m1006 §2.4):
    ///
    ///   * a screen colour of 11 (expanded 90) under bldy 3 is 120 → 5-bit 15,
    ///     where the plain 5-bit `11 + ((31 - 11) * 3 >> 4)` gives 14;
    ///   * a white screen darkened by one is `(240, 239, 239)` — the green and
    ///     the blue lose the borrow the red keeps, because the byte masks
    ///     drop it (`0xFF00 - 0xFF0 = 0xEF10`, masked back to `0xEF00`).
    #[test]
    fn the_brightness_registers_mix_in_eight_bit_expanded_colours() {
        // The lighten: bldy 3.
        assert_eq!(blend_byte(90, 0, true, 3), 120, "the ROM's own 15 at bldy 3");
        assert_eq!(blend_byte(90, 8, true, 3), 120);
        assert_eq!(blend_byte(90, 16, true, 3), 120);
        // The darken: white, bldy 1 — (240, 239, 239) in the ROM's frames.
        assert_eq!(blend_byte(255, 0, false, 1), 240, "the red keeps its unit");
        assert_eq!(blend_byte(255, 8, false, 1), 239, "the green loses one");
        assert_eq!(blend_byte(255, 16, false, 1), 239, "…and so does the blue");
        // …and the mask truncation is load-bearing: without the shift the
        // green would come back at 240 like the red.
        assert_eq!(255 - 255 * 1 / 16, 240, "the unshifted arithmetic");
    }

    /// `BeginNormalPaletteFade`'s negative-delay rule: the delay is traded
    /// for speed (`deltaY += -delay`, `delay = 0`), which is how the bag and
    /// the party screen fade at four a step instead of two
    /// (src/item_menu.c:510/924, src/party_menu.c:597/611). A *positive*
    /// delay instead holds each step for that many frames
    /// (`UpdateNormalPaletteFade`'s `delayCounter` gate), and either way the
    /// fade finishes one update after the last step — that frame still draws
    /// the landed value (`softwareFadeFinishing`).
    #[test]
    fn fade_delays_carry_speed_and_pauses() {
        // `UpdateNormalPaletteFade` blends one palette half an update and
        // only the OBJ half steps `y` (src/palette.c:393-460), so the fade's
        // *visible* rate is `deltaY` every two frames.
        let mut fast = PaletteFade::begin_with_delay(0, 16, -2);
        let mut ys = vec![fast.y()];
        while fast.active {
            fast.tick();
            ys.push(fast.y());
        }
        assert_eq!(
            ys,
            vec![0, 4, 4, 8, 8, 12, 12, 16, 16, 16],
            "deltaY 4, two frames a step, then the frame that clears `active`"
        );

        // `BeginNormalPaletteFade`'s negative delay is traded for speed
        // (`deltaY += -delay`), a *positive* one holds each BG pass.
        let mut slow = PaletteFade::begin_with_delay(16, 0, 2);
        let mut ys = vec![slow.y()];
        while slow.active {
            slow.tick();
            ys.push(slow.y());
        }
        assert_eq!(&ys[..8], &[16, 14, 14, 12, 12, 12, 12, 10], "delay 2");
        assert_eq!(ys[ys.len() - 2..], [0, 0]);
    }

    /// The OPTION screen's FRAME row is the save block's
    /// `optionsWindowFrameType`: moving it re-draws every user window with
    /// that design's own tiles and palette the moment the row moves
    /// (`GetUserWindowGraphics` + `LoadBgTiles`, src/option_menu.c:379), and
    /// the value rides the save like the other options.
    #[test]
    fn option_frame_row_switches_the_user_window_art() {
        let mut g = game_on("Route1", 12, 6);
        open_option_menu(&mut g);
        // Row 5 = FRAME; LEFT from TYPE 1 wraps to TYPE 10 (index 9).
        for _ in 0..5 {
            press(&mut g, GbButton::Down);
        }
        press(&mut g, GbButton::Left);
        assert_eq!(g.frame_type, 9);
        assert_eq!(
            crate::battle::user_frame_type(),
            9,
            "the drawers' own global moves with the row"
        );
        assert_eq!(
            g.menu.as_ref().map(|m| m.option_frame_label()),
            Some("TYPE10".to_string())
        );
        let save = g.to_save();
        crate::battle::set_user_frame_type(0);
        let mut g2 = FireRedGame::new("Route1").unwrap();
        g2.load_save(&save);
        assert_eq!(g2.frame_type, 9);
        assert_eq!(crate::battle::user_frame_type(), 9, "a load redraws too");
        crate::battle::set_user_frame_type(0);
    }

    /// The ten designs really are different art: type 1's rings against type
    /// 10's own palette (the pink set) differ at the frame's own pixels.
    #[test]
    fn user_window_frame_types_draw_different_art() {
        use dotzuki_engine::render::{FrameBuffer, Rgba};
        let cfg = dotzuki_engine::render_config::RenderConfig::new(240, 160);
        let mut fb = FrameBuffer::new(cfg, Rgba::rgb(0, 0, 0));
        crate::battle::set_user_frame_type(0);
        crate::battle::draw_user_window(&mut fb, 16, 16, 32, 16);
        let one = fb.get_pixel(9, 20);
        crate::battle::set_user_frame_type(9);
        crate::battle::draw_user_window(&mut fb, 16, 16, 32, 16);
        let ten = fb.get_pixel(9, 20);
        crate::battle::set_user_frame_type(0);
        assert_ne!(one, ten, "the frame art follows the setting");
        assert_eq!(
            ten.map(|c| (c.r, c.g, c.b)),
            Some((231, 206, 239)),
            "type 10's own ring colour"
        );
    }

    /// Party page draws the 32×32 menu icon top-right (non-blank pixels in
    /// the (150,8)..(182,40) window).
    #[test]
    fn party_page_draws_icon() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("Route1", 12, 6);
        press(&mut g, GbButton::Start);
        menu_cursor_to(&mut g, "POKéMON");
        press(&mut g, GbButton::A); // POKéMON page
        pump_menu_entry(&mut g); // the page's own load + fade-in (M650)
        assert!(matches!(
            g.menu.as_ref().unwrap().state,
            crate::battle::MenuState::Party
        ));
        let mut fb = FrameBuffer::new(
            RenderConfig::new(GBA_SCREEN_WIDTH, GBA_SCREEN_HEIGHT),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        let mut non_blank = 0u32;
        let panel_px = [0xF8, 0xF8, 0xF8, 0xFF];
        for y in 8..40 {
            for x in 150..182 {
                let i = (y * GBA_SCREEN_WIDTH + x) as usize * 4;
                if fb.data[i..i + 4] != panel_px {
                    non_blank += 1;
                }
            }
        }
        assert!(non_blank > 0, "party icon drawn (non_blank={})", non_blank);
    }

    /// Dex list rows draw a 16x16 half-sampled icon left of the name.
    #[test]
    fn dex_list_draws_icons() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("Route1", 12, 6);
        g.set_flag("FLAG_SYS_POKEDEX_GET"); // dex unlocked in tests
        g.dex_catch("CHARMANDER");
        g.battle = None;
        dex_ui_open(&mut g);
        // The table of contents' ▶ is on NUMERICAL MODE; A opens its list.
        dex_ui_key(&mut g, GbButton::A, "Numerical", 6);
        assert_eq!(dex_ui_state(&g)["main"], "Numerical", "the list page");
        let mut fb = FrameBuffer::new(
            RenderConfig::new(GBA_SCREEN_WIDTH, GBA_SCREEN_HEIGHT),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        // First list row icon window: (24,74)..(40,90).
        let mut non_blank = 0u32;
        let panel_px = [0xF8, 0xF8, 0xF8, 0xFF];
        for y in 74..90 {
            for x in 24..40 {
                let i = (y * GBA_SCREEN_WIDTH + x) as usize * 4;
                if fb.data[i..i + 4] != panel_px {
                    non_blank += 1;
                }
            }
        }
        assert!(non_blank > 0, "dex row icon drawn (non_blank={})", non_blank);
    }

    /// 走到 `Task_NewGameScene`（src/oak_speech.c:708-795）那 11 格交完棒 ——
    /// `start_intro()` 之后屏幕先归它，Controls Guide 要到 case 10 才起来。
    fn skip_new_game_scene(g: &mut FireRedGame) {
        let idle = InputState::new();
        for _ in 0..40 {
            if g.intro.is_some() {
                return;
            }
            g.update(&idle);
        }
        panic!("Task_NewGameScene 没交棒（case 10 之后 intro 就该在了）");
    }

    /// New-game cut-scene: NEW GAME starts the controls-guide + Pikachu +
    /// Oak-speech scene on its own screen (no map behind it); the world
    /// loads into the bedroom only when it finishes.
    #[test]
    fn player_naming_timer_retries_reseed_and_rival_preserves_shared_stream() {
        fn finished_fade() -> crate::fade::PaletteFade {
            let mut fade=NameEntry::begin_palette_fade(0,16);
            while fade.active() {fade.tick();}
            fade
        }
        for female in [false,true] {
            let mut g=game_on("PalletTown",6,8);
            g.intro=Some(Box::new(IntroScene::new()));
            g.intro.as_mut().unwrap().player_female=female;
            for seed in [36275u16,43082u16] {
                g.intro.as_mut().unwrap().naming_transition=Some(IntroNamingTransition::Out {
                    rival:false,fade:finished_fade()});
                let clock=rng_clock_checkpoint(&g);
                g.update(&InputState::new());
                assert_eq!(rng_action_draws(&g,clock),1,"default name draws before PLAYER timer starts");
                assert!(g.startup_timer.enabled());
                assert_eq!(g.startup_timer.counter(),0,"each disabled PLAYER reentry reloads");
                idle_frames(&mut g,3);
                // Supply the observed original read phase explicitly. This
                // checks the real exit event, not autonomous CPU phase parity.
                let delta=seed.wrapping_sub(g.startup_timer.counter()).wrapping_sub(18752);
                g.startup_timer.advance_cycles(u64::from(delta));
                g.intro.as_mut().unwrap().naming_transition=Some(IntroNamingTransition::ReturnOut {fade:finished_fade()});
                let calls=g.rng.calls();g.update(&InputState::new());
                assert_eq!((g.rng.state(),g.rng.calls()),(u32::from(seed),calls+1));
                assert_eq!(g.startup_timer.generated_lower(),seed);
                assert!(!g.startup_timer.enabled());
                let mut expected=g.rng.clone();
                for _ in 0..6 {
                    g.update(&InputState::new());expected.next(65536);
                    assert_eq!(g.rng.state(),expected.state(),"PLAYER exit seeds once before returning to Oak");
                    assert_eq!(g.startup_timer.counter(),seed);
                }
            }
            g.intro.as_mut().unwrap().naming_transition=Some(IntroNamingTransition::Out {rival:true,fade:finished_fade()});
            let mut expected=g.rng.clone();g.update(&InputState::new());expected.next(65536);
            assert_eq!(g.rng.state(),expected.state());assert!(!g.startup_timer.enabled());
            g.intro.as_mut().unwrap().naming_transition=Some(IntroNamingTransition::ReturnOut {fade:finished_fade()});
            g.update(&InputState::new());expected.next(65536);
            assert_eq!(g.rng.state(),expected.state(),"RIVAL exit never reseeds");
            assert_eq!(g.startup_timer.generated_lower(),43082);
        }
    }

    #[test]
    fn new_game_coins_start_empty_and_continue_keeps_saved_balance() {
        let mut g = FireRedGame::new_internal("PalletTown", false).unwrap();
        assert_eq!(g.coins, 0, "ClearSav1, not a funded Game Corner fixture");
        assert_eq!(g.to_save().coins, 0);
        for balance in [0, 200, 9999] {
            // An existing SAVE owns its balance, even before a Coin Case is
            // obtained. Fixing NEW GAME must not rewrite those saved coins.
            g.coins = balance;
            let encoded = g.to_save().to_json();
            let saved: firered_data::SaveState = serde_json::from_str(&encoded).unwrap();
            let mut loaded = FireRedGame::new("PalletTown").unwrap();
            assert_eq!(loaded.coins, 0);
            loaded.load_save(&saved);
            assert_eq!(loaded.coins, balance);
            assert_eq!(loaded.to_save().coins, balance);
        }
    }

    #[test]
    fn new_game_intro_scene_flow() {
        let mut g = fresh_game("PalletTown", 6, 8); // any map: the scene covers it
        g.coins = 200; // NewGameInitData must clear a prior session's balance.
        g.quest_log.begin(firered_data::quest_log::NativeScene::from_bytes(include_bytes!(
            "../../../../../docs/regression-quest-log-rom/pallet_scene.bin")).unwrap());
        assert!(g.to_save().quest_log.is_some());
        g.object_templates.slots_mut()[63] = firered_data::object_templates::Template::from_bytes([255; 24]);
        g.rng = EncounterRng::from_native_state(1);
        g.seed_wild_encounter_rng(); // title's ResetMenuAndMonGlobals
        assert_eq!(g.wild_encounter.rng_state,0x41c6);
        let rate_state=g.wild_encounter.clone();
        g.start_intro();
        // 先让 `Task_NewGameScene` 的那 11 格跑完（它自己那几帧整屏只有底色）。
        skip_new_game_scene(&mut g);
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        assert!(g.intro.is_some(), "cut-scene owns the screen");
        // Page through the scripted screens (3 controls + 3 pika + the speech's
        // messages), paragraph by paragraph. New A presses accelerate the
        // printer; a completed paragraph requires a fresh press to advance.
        // Budget enough callbacks for visible glyphs instead of whole-page skips.
        for _ in 0..2000 {
            press(&mut g, GbButton::A);
            if g.intro.as_ref().unwrap().name_entry.is_some() {
                break;
            }
        }
        let e = g.intro.as_ref().unwrap().name_entry.as_ref().expect("player naming");
        assert!(!e.is_rival(), "player names first");
        // Type RED: R (row 2, col 5), E (0, 4), D (0, 3); END is the button
        // column's OK button (`x` = the page's column count, `y` = BUTTON_OK).
        fn move_to(g: &mut FireRedGame, r: i32, c: i32) {
            for _ in 0..80 {
                let e = g.intro.as_ref().unwrap().name_entry.as_ref().unwrap();
                if (e.y, e.x) == (r, c) {
                    return;
                }
                if e.x >= e.column_count() {
                    // Step off the button column first: moving down/up there
                    // walks the three buttons, not the keyboard.
                    press(g, GbButton::Left);
                } else if e.y != r {
                    press(g, if e.y < r { GbButton::Down } else { GbButton::Up });
                } else {
                    press(g, if e.x < c { GbButton::Right } else { GbButton::Left });
                }
            }
            panic!("cursor stuck");
        }
        for &(r, c) in &[(2i32, 5i32), (0, 4), (0, 3)] {
            move_to(&mut g, r, c);
            press(&mut g, GbButton::A);
        }
        // Onto the button column from key row 3 (`sKeyRowToButtonRow[3]` = 2,
        // the OK button) and confirm.
        move_to(&mut g, 3, 0);
        press(&mut g, GbButton::Left);
        {
            let e = g.intro.as_ref().unwrap().name_entry.as_ref().unwrap();
            assert_eq!((e.x, e.y), (e.column_count(), BUTTON_OK));
        }
        press(&mut g, GbButton::A);
        assert_eq!(g.player_name, "RED", "player name confirmed");
        // Grandson pages, then the rival naming screen.
        for _ in 0..2000 {
            press(&mut g, GbButton::A);
            if g.intro.as_ref().unwrap().name_entry.as_ref().is_some_and(NameEntry::is_rival)
                && g.intro.as_ref().unwrap().naming_transition.is_none() {
                break;
            }
        }
        assert!(
            g.intro.as_ref().unwrap().name_entry.as_ref().unwrap().is_rival(),
            "rival naming screen"
        );
        // Type BLUE: B (row 0, col 1), L (1, 5), U (3, 1), E (0, 4), then the
        // button column's OK from key row 3 (LEFT off column 0 wraps onto it).
        for &(r, c) in &[(0i32, 1i32), (1, 5), (3, 1), (0, 4)] {
            move_to(&mut g, r, c);
            press(&mut g, GbButton::A);
        }
        move_to(&mut g, 3, 0);
        press(&mut g, GbButton::Left);
        press(&mut g, GbButton::A);
        assert_eq!(g.rival_name, "BLUE", "rival name confirmed");
        // Send-off pages, then the scene ends: the world loads in the bedroom.
        for _ in 0..1200 {
            let clock=rng_clock_checkpoint(&g);
            let mut expected=g.rng.clone();expected.next(65536);
            let expected_id=(expected.next(65536)<<16)|u32::from(g.startup_timer.generated_lower());
            init_keys();let mut input=InputState::new();input.begin_frame();input.press(GbButton::A);
            g.update(&input);
            if g.intro.is_none() {
                assert_eq!(g.trainer_id,expected_id,"NewGameInitData takes its one shared Random after VBlank");
                assert_eq!(rng_action_draws(&g,clock),1,"one actual ID draw at the handoff");
                break;
            }
        }
        assert!(g.intro.is_none(), "cut-scene finished");
        assert_eq!(g.map.name(), "PalletTown_PlayersHouse_2F", "spawns in the bedroom");
        assert_eq!(g.actor.tile(), (6, 6), "CB2_NewGame warp dest");
        assert!(g.to_save().quest_log.is_none(),"ResetQuestLog ran with native new-game initialization");
        assert!(g.different_save_file, "NewGameInitData marks an adventure that has not saved");
        assert_eq!(g.coins, 0, "NewGameInitData clears coins at the bedroom handoff");
        assert_eq!((g.wild_encounter.rng_state,g.wild_encounter.rate_draws),
            (rate_state.rng_state,rate_state.rate_draws),"the entire naming/Oak/bedroom handoff preserves the title's rate seed");
        assert_eq!(g.object_templates.bytes(), [0; 1536], "ClearSav1 discards prior templates before loading the empty bedroom header");
        // Names persist through save/load.
        let save = g.to_save();
        let mut g2 = FireRedGame::new("PalletTown").unwrap();
        g2.load_save(&save);
        assert_eq!(g2.coins, 0, "a new adventure's zero balance survives Continue");
        assert!(!g2.different_save_file, "Continue resets gDifferentSaveFile");
        assert_eq!(g2.player_name, "RED");
        assert_eq!(g2.rival_name, "BLUE");
    }

    /// M550: the naming keyboard's pages are the reference's own
    /// (`sKeyboardChars`, naming_screen.c:378-392) — including the SYMBOLS
    /// page's glyph keys (`!?♂♀/-`, `…“”‘'`), which the port used to trim
    /// because its byte-indexed rows could not hold them, and because the
    /// apostrophe had no charmap entry until M549. Every key on every page is
    /// something the font can actually print.
    #[test]
    fn the_naming_keyboard_pages_are_the_reference_layout() {
        assert_eq!(KB_PAGES.len(), 3, "UPPER / LOWER / SYMBOLS");
        assert_eq!(KB_PAGE_COLS, [8, 8, 6], "sPageColumnCounts");
        assert_eq!(
            KB_PAGES[KB_PAGE_SYMBOLS],
            &["01234", "56789", "!?♂♀/-", "…“”‘'"],
            "the symbols page is the reference's four rows"
        );
        assert_eq!(KB_PAGES[KB_PAGE_UPPER][0], "ABCDEF .");
        assert_eq!(KB_PAGES[KB_PAGE_LOWER][0], "abcdef .");
        for (page, rows) in KB_PAGES.iter().enumerate() {
            for (r, row) in rows.iter().enumerate() {
                assert!(
                    row.chars().count() <= KB_PAGE_COLS[page],
                    "page {page} row {r} is wider than the page's columns"
                );
                for ch in row.chars() {
                    if ch == ' ' {
                        continue;
                    }
                    assert!(
                        firered_data::LatinFont::code_char(ch).is_some(),
                        "keyboard key {ch:?} has no glyph"
                    );
                }
            }
        }
    }

    /// M551: the keys sit where the ROM's own column table puts them
    /// (`sPageColumnXPos`, naming_screen.c:405-409) — the letters group
    /// three-and-five, the symbols are evenly spaced.
    #[test]
    fn the_naming_keyboard_columns_follow_the_roms_table() {
        assert_eq!(KB_PAGE_X[KB_PAGE_UPPER], [0, 12, 24, 56, 68, 80, 92, 123]);
        assert_eq!(KB_PAGE_X[KB_PAGE_LOWER], [0, 12, 24, 56, 68, 80, 92, 123]);
        assert_eq!(KB_PAGE_X[KB_PAGE_SYMBOLS][..6], [0, 22, 44, 66, 88, 110]);
        // Every key of every page lands inside the 240px screen.
        for (page, rows) in KB_PAGES.iter().enumerate() {
            for row in rows.iter() {
                for (c, _) in row.chars().enumerate() {
                    let x = 12 + KB_PAGE_X[page][c];
                    assert!(
                        (12..SCREEN_W - 12).contains(&x),
                        "page {page} column {c} sits at {x}"
                    );
                }
            }
        }
        // And the drawing really uses them: the symbols page's two leftmost
        // keys are 22px apart, not the 24 the grid used to hard-code.
        let mut e = NameEntry::new(false);
        e.page = KB_PAGE_SYMBOLS;
        let mut g = game_on("PalletTown", 8, 9);
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(
                SCREEN_W as u32,
                SCREEN_H as u32,
            ),
            Rgba::rgb(0, 0, 0),
        );
        e.draw(&mut fb);
        let _ = &mut g;
        // The keyboard window's own row 0 (`PrintKeyboardKeys`'s pen (0, 1) in
        // the window at (3, 10)): the labels are white on the blue fill.
        let band = 81..89;
        let inked = |x: i32| {
            band.clone().any(|y| {
                fb.get_pixel(x as u32, y as u32)
                    .map(|p| (p.r, p.g, p.b) == (255, 255, 255))
                    .unwrap_or(false)
            })
        };
        // Row 0 holds `01234` on the symbols page's own columns (0, 22, 44 …)
        // nine pixels into each cell — the 22px gut between the first two keys
        // is empty.
        assert!((33..40).any(inked), "the `0` key's ink sits at 24 + 9");
        assert!((55..62).any(inked), "the `1` key sits 22px along");
        assert!(!(43..55).any(inked), "and the 22px gut between them is empty");
        // The page's own backdrop is the naming screen's art now: its top-left
        // stripe is not the flat paper the port used to paint.
        assert_ne!(fb.get_pixel(2, 20).map(|p| (p.r, p.g, p.b)), Some((248, 248, 248)));
    }

    fn reach_player_keyboard_for_test(g: &mut FireRedGame) {
        // Drive the actual controls, Pikachu, Oak and portrait transitions.
        // Opening the NameEntry alone is not enough: its loader/fade must
        // finish before testing keyboard input.
        for _ in 0..2000 {
            press(g, GbButton::A);
            if g.intro.as_ref().is_some_and(|scene|
                scene.name_entry.as_ref().is_some_and(|entry| !entry.is_rival())
                    && scene.naming_transition.is_none()) { return; }
        }
        panic!("player keyboard did not become ready: {}",g.debug_state());
    }

    /// The SYMBOLS page types its own glyphs: page to it, walk to the
    /// apostrophe (row 3, the last key) and press A — the key that used to
    /// push a byte-indexed stray instead of `'`.
    #[test]
    fn the_symbols_page_types_its_glyphs() {
        let mut g = fresh_game("PalletTown", 6, 8);
        g.start_intro();
        skip_new_game_scene(&mut g);
        reach_player_keyboard_for_test(&mut g);
        fn entry(g: &FireRedGame) -> &NameEntry {
            g.intro.as_ref().unwrap().name_entry.as_ref().unwrap()
        }
        assert!(entry(&g).name().is_empty());
        // The PAGE button is the button column's first row: one LEFT from the
        // first key wraps onto it (`HandleDpadMovement`: x < 0 → the column
        // count, and `sKeyRowToButtonRow[0]` = 0).
        press(&mut g, GbButton::Left);
        assert_eq!((entry(&g).x, entry(&g).y), (8, BUTTON_PAGE));
        press(&mut g, GbButton::A); // UPPER -> LOWER
        idle_frames(&mut g, 40); // the BG scroll runs 32 frames
        assert_eq!(entry(&g).page, KB_PAGE_LOWER);
        press(&mut g, GbButton::A); // LOWER -> SYMBOLS
        idle_frames(&mut g, 40);
        assert_eq!(entry(&g).page, KB_PAGE_SYMBOLS);
        // The symbols page is six columns wide: the cursor is clamped to the
        // new page's own column count (`MainState_WaitPageSwap`).
        assert_eq!((entry(&g).x, entry(&g).y), (6, BUTTON_PAGE));
        // Off the button column onto the row it came from (`sButtonRowToKeyRow`
        // [0] = 0) …
        press(&mut g, GbButton::Left);
        assert_eq!((entry(&g).x, entry(&g).y), (5, 0));
        // … down to the ellipsis row and left to its first key.
        for _ in 0..3 {
            press(&mut g, GbButton::Down);
        }
        for _ in 0..5 {
            press(&mut g, GbButton::Left);
        }
        assert_eq!((entry(&g).x, entry(&g).y), (0, 3));
        press(&mut g, GbButton::A);
        assert_eq!(entry(&g).name(), "…");
        // The apostrophe is the fifth key of that row (`… “ ” ‘ '`), right
        // before the page's empty sixth column.
        for _ in 0..4 {
            press(&mut g, GbButton::Right);
        }
        assert_eq!((entry(&g).x, entry(&g).y), (4, 3));
        press(&mut g, GbButton::A);
        assert_eq!(entry(&g).name(), "…'");
        // ROM 0x3e22d0: the sixth column is zero-filled CHAR_SPACE,
        // even though no visible key label is printed there.
        press(&mut g, GbButton::Right);
        assert_eq!((entry(&g).x, entry(&g).y), (5, 3));
        press(&mut g, GbButton::A);
        assert_eq!(entry(&g).name(), "…' ");
        // The next Right steps onto the button column, at the button
        // key row 3 maps to (`sKeyRowToButtonRow[3]` = 2, the OK button).
        press(&mut g, GbButton::Right);
        assert_eq!((entry(&g).x, entry(&g).y), (6, BUTTON_OK));
        press(&mut g, GbButton::Down);
        assert_eq!((entry(&g).x, entry(&g).y), (6, BUTTON_PAGE), "the button column wraps");
        // Row 2 is `!?♂♀/-`: back onto the keys (row 0, from the PAGE button)
        // and down twice.
        press(&mut g, GbButton::Left);
        assert_eq!((entry(&g).x, entry(&g).y), (5, 0));
        press(&mut g, GbButton::Down);
        press(&mut g, GbButton::Down);
        for _ in 0..3 {
            press(&mut g, GbButton::Left);
        }
        assert_eq!((entry(&g).x, entry(&g).y), (2, 2));
        press(&mut g, GbButton::A);
        assert_eq!(entry(&g).name(), "…' ♂");
    }

    /// Naming screen keyboard: PAGE cycles pages, DEL removes a character,
    /// and the reference layouts load (decomp sKeyboardChars).
    #[test]
    fn name_entry_page_and_del() {
        let mut g = fresh_game("PalletTown", 6, 8);
        g.start_intro();
        skip_new_game_scene(&mut g);
        // Page through to the player naming screen.
        reach_player_keyboard_for_test(&mut g);
        let e = g.intro.as_ref().unwrap().name_entry.as_ref().unwrap();
        assert_eq!(e.name(), "");
        fn entry(g: &FireRedGame) -> &NameEntry {
            g.intro.as_ref().unwrap().name_entry.as_ref().unwrap()
        }
        let move_to = |g: &mut FireRedGame, r: i32, c: i32| {
            for _ in 0..80 {
                if (entry(g).y, entry(g).x) == (r, c) {
                    return;
                }
                if entry(g).x >= entry(g).column_count() {
                    press(g, GbButton::Left);
                } else if entry(g).y != r {
                    press(g, if entry(g).y < r { GbButton::Down } else { GbButton::Up });
                } else {
                    press(g, if entry(g).x < c { GbButton::Right } else { GbButton::Left });
                }
            }
        };
        press(&mut g, GbButton::A); // A at (0,0)
        move_to(&mut g, 0, 1);
        press(&mut g, GbButton::A); // B
        assert_eq!(entry(&g).name(), "AB");
        // The DEL button is the button column's middle row: walk to key row 1
        // (LEFT onto the column from there maps there, `sKeyRowToButtonRow[1]`)
        // and press A.
        move_to(&mut g, 1, 0);
        press(&mut g, GbButton::Left);
        assert_eq!(entry(&g).y, BUTTON_BACK);
        press(&mut g, GbButton::A); // DEL
        assert_eq!(entry(&g).name(), "A");
        // Back onto the keys and left again — the middle button returns to the
        // row it came from (`tButtonId`) …
        press(&mut g, GbButton::Left);
        assert_eq!((entry(&g).y, entry(&g).x), (1, entry(&g).column_count() - 1));
        // … and PAGE (the column's top row) cycles the pages.
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::Right);
        assert_eq!(entry(&g).y, BUTTON_PAGE);
        press(&mut g, GbButton::A); // PAGE -> lower
        idle_frames(&mut g, 40);
        assert_eq!(entry(&g).page, KB_PAGE_LOWER);
        press(&mut g, GbButton::A); // PAGE -> symbols
        idle_frames(&mut g, 40);
        assert_eq!(entry(&g).page, KB_PAGE_SYMBOLS);
        press(&mut g, GbButton::A); // PAGE -> back to upper
        idle_frames(&mut g, 40);
        assert_eq!(entry(&g).page, KB_PAGE_UPPER);
    }

    /// WALK_SEQUENCE NPC: MT_EMBER's crush girl loops her route (DOWN_RIGHT_
    /// UP_LEFT); she must return near home after a full loop and never leave
    /// the map.
    #[test]
    fn walk_sequence_npc_loops() {
        let mut g = game_on("MtEmber_Exterior", 20, 35);
        let girl = g.npcs.iter_mut().find(|n| n.script == "MtEmber_Exterior_EventScript_Jocelyn").expect("jocelyn");
        assert_eq!(girl.movement, NpcMovement::Route);
        assert_eq!(girl.route.len(), 4);
        // Tick many frames: she cycles (walking_to set at least once) and
        // her tile never collides (stays a valid tile).
        let mut saw_walk = false;
        for _ in 0..400 {
            let mut input = InputState::new();
            input.begin_frame();
            g.update(&input);
            if let Some(girl) = g.npcs.iter().find(|n| n.script == "MtEmber_Exterior_EventScript_Jocelyn") {
                if girl.walking_to.is_some() {
                    saw_walk = true;
                }
                assert!(
                    !g.map.is_blocked(girl.tile().0, girl.tile().1),
                    "route stays walkable"
                );
            }
        }
        assert!(saw_walk, "jocelyn walks her route loop");
    }

    /// BAG page: heal the lead from the menu; balls are refused.
    #[test]
    fn bag_menu_uses_items() {
        let mut g = game_on("Route1", 12, 6);
        g.party[0].hp = g.party[0].max_hp.saturating_sub(12);
        field_bag_root(&mut g);
        field_bag_select(&mut g, "POTION");
        field_bag_choice(&mut g, "USE");
        medicine_picker(&mut g);
        press(&mut g, GbButton::A);
        medicine_skip(&mut g);
        assert_eq!(g.bag.count("POTION"), 2, "potion consumed");
        assert_eq!(g.party[0].hp, g.party[0].max_hp, "potion caps at max hp");
        assert!(medicine_state(&g)["message"].as_str().unwrap().contains("HP was restored"));
        medicine_ack(&mut g);
        field_bag_select(&mut g, "POKE_BALL");
        assert_eq!(field_bag_state(&g)["field_bag"]["choices"], serde_json::json!(["GIVE", "TOSS", "CANCEL"]));
        press(&mut g, GbButton::B);
        field_bag_ready(&mut g);
        assert_eq!(g.bag.count("POKE_BALL"), 5, "ball not consumed");
        press(&mut g, GbButton::B);
        parent029_start_ready(&mut g);
        assert_eq!(g.menu.as_ref().unwrap().root_items()[g.menu.as_ref().unwrap().cursor], "BAG");
        press(&mut g, GbButton::B);
        assert!(g.menu.is_none());
    }

    /// Party menu ITEM action: give a bag item to a member (it shows as
    /// held on the party list), then take it back into the bag.
    #[test]
    fn party_menu_gives_and_takes_held_items() {
        let mut g = game_on("Route1", 10, 6);
        g.bag.add("MIRACLE_SEED", 1);
        // Start -> POKéMON (A) -> MonMenu (A) -> ITEM (Down, A) -> chooser.
        give_menu_press(&mut g, GbButton::Start);
        pump_menu(&mut g);
        menu_cursor_to(&mut g, "POKéMON");
        give_menu_press(&mut g, GbButton::A); // POKéMON -> party page
        pump_menu_entry(&mut g); // the page's own load + fade-in (M650)
        give_menu_press(&mut g, GbButton::A); // MonMenu (SWITCH/ITEM/CANCEL)
        give_menu_press(&mut g, GbButton::Down); // ITEM
        give_menu_press(&mut g, GbButton::A);
        assert!(matches!(g.menu.as_ref().unwrap().state,crate::battle::MenuState::ItemMenu{row:0}),"ITEM opens GIVE/TAKE/CANCEL");
        tap_frame(&mut g,GbButton::A); // GIVE closes Party, then loads selecting Bag.
        wait_native_give_menu(&mut g, crate::battle::MenuState::Bag);
        // Walk the chooser down to the MIRACLE_SEED entry.
        let pos = crate::battle::StartMenu::pocket_items(&g.bag, &g.items, 0)
            .iter()
            .position(|(n, _)| n == "MIRACLE_SEED")
            .unwrap();
        for _ in 0..pos {
            tap_frame(&mut g, GbButton::Down);
        }
        tap_frame(&mut g, GbButton::A); // Select, close Bag, then load the same member.
        for _ in 0..4096 {
            if g.native_party_item_give.is_some() {break;}
            idle_frames(&mut g,1);
        }
        assert!(g.native_party_item_give.is_some(),"native GIVE task reached after real parent loader");
        assert_eq!(g.bag.count("MIRACLE_SEED"), 0, "bag item moved");
        assert_eq!(
            g.party[0].held_item.as_deref(),
            Some("MIRACLE_SEED"),
            "lead now holds the seed"
        );
        assert!(g.native_party_item_give.is_some(),"native receipt owns the party callback");
        finish_mail_receipt(&mut g); // original FC09 and next owner/VBlank handoff
        // The held mon still offers ITEM, then GIVE/TAKE/CANCEL.
        give_menu_press(&mut g, GbButton::A); // MonMenu
        assert!(matches!(g.menu.as_ref().unwrap().state,crate::battle::MenuState::MonMenu),"{}",g.debug_server_state());
        give_menu_press(&mut g, GbButton::Down); // ITEM
        give_menu_press(&mut g, GbButton::A); // ITEM
        give_menu_press(&mut g, GbButton::Down); // TAKE
        give_menu_press(&mut g, GbButton::A);
        assert_eq!(g.bag.count("MIRACLE_SEED"), 1, "item returned to the bag");
        assert_eq!(g.party[0].held_item, None, "mon no longer holds it");
        assert_eq!(g.debug_server_state()["party_item_native"]["taking"],true);
        finish_mail_receipt(&mut g);
        assert!(matches!(g.menu.as_ref().unwrap().state,crate::battle::MenuState::Party));
    }

    /// Mon-targeted bag items route through the party chooser: a POTION can
    /// heal a wounded BACKUP, not just the lead.
    #[test]
    fn bag_target_chooser_heals_backup() {
        let mut g = game_on("Route1", 12, 6);
        g.party.push(firered_data::Mon::new(&g.pokedex, "PIDGEY", 6, &["TACKLE"]));
        g.party[1].max_hp = 40;
        g.party[1].hp = 10;
        let potions_before = g.bag.count("POTION") + 1;
        g.bag.add("POTION", 1);
        press(&mut g, GbButton::Start);
        pump_menu(&mut g);
        menu_cursor_to(&mut g, "BAG");
        press(&mut g, GbButton::A);
        field_bag_ready(&mut g);field_bag_select(&mut g,"POTION");field_bag_choice(&mut g,"USE");medicine_picker(&mut g);
        press(&mut g, GbButton::Down);
        press(&mut g, GbButton::A);
        medicine_skip(&mut g);
        assert_eq!(g.bag.count("POTION"),potions_before-1,"potion consumed");
        assert_eq!(g.party[1].hp,30,"backup healed 20");
        assert_eq!(g.party[0].hp,g.party[0].max_hp,"lead untouched");
        assert!(medicine_state(&g)["message"].as_str().unwrap().contains("HP was restored"));
        medicine_ack(&mut g);
    }

    /// The roaming beast: species follows the starter (roamer.c
    /// GetRoamerSpecies), and its stored IVs / HP / status ride into battle
    /// (CreateRoamerMonInstance).
    #[test]
    fn roamer_battle_uses_carried_state() {
        let mut g = game_on("Route1", 10, 6);
        g.story_flags.push("starter_CHARMANDER".into());
        g.roamer = Some(firered_data::roamer::RoamerState {
            species: firered_data::roamer::roamer_species("CHARMANDER").into(),
            level: firered_data::roamer::ROAMER_LEVEL,
            ivs: [31; 6],
            hp: 5,
            personality: Some(0x1234_5678),
            status: Some(firered_data::StatusCondition::Sleep(4)),
            active: true,
            location: "Route1".into(),
            history: Default::default(),
        });
        g.pending_encounter = Some(("RATTATA".into(), 3));
        g.pending_roamer = true;
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        let b = g.battle.as_ref().expect("roamer battle starts");
        assert_eq!(b.enemy.species, "SUICUNE", "charmander pick => suicune");
        assert_eq!(b.enemy.level, 50);
        assert_eq!(b.enemy.ivs, [31, 7, 0, 0, 0, 0], "native low-byte IV bug");
        assert_eq!(g.roamer.as_ref().unwrap().ivs, [31; 6], "stored IVs intact");
        assert_eq!(b.enemy.hp, 5, "carried HP rides in");
        assert!(
            matches!(b.enemy_status, firered_data::StatusCondition::Sleep(4)),
            "carried status rides in"
        );
        // The stored word rides in too: nature re-derived, OT is the
        // player's id and the shiny check is live (M311).
        assert_eq!(b.enemy.personality, 0x1234_5678);
        assert_eq!(b.enemy.nature as u32, 0x1234_5678 % 25);
        assert_eq!(b.enemy.ot_id, g.trainer_id);
        assert_eq!(b.enemy.shiny, b.enemy.shiny_value() < 8);
        // Its moves are `CreateMon`'s own (`CreateRoamerMonInstance` →
        // `CreateMonWithIVsPersonality`, src/roamer.c:206-209): SUICUNE's table
        // lists six rows by L50 and repeats none, so the uniform rule and the
        // old tail-of-table both give these four (M1013 §1).
        let moves: Vec<(&str, u8)> = b.enemy.moves.iter().map(|(n, pp)| (n.as_str(), *pp)).collect();
        assert_eq!(
            moves,
            [
                ("BUBBLE_BEAM", 20),
                ("RAIN_DANCE", 5),
                ("GUST", 35),
                ("AURORA_BEAM", 20)
            ],
            "the beast's initial moveset (pp from assets/pokedex.json)"
        );
    }

    #[test]
    fn roamer_actual_flee_returns_to_field_and_preserves_carried_state() {
        let mut g=game_on("Route1",10,6);
        g.party=vec![Mon::new(&g.pokedex,"MAGIKARP",30,&["SPLASH"])];
        g.roamer=Some(firered_data::roamer::RoamerState {
            species:"SUICUNE".into(),level:50,ivs:[0;6],hp:5,
            personality:Some(0x12345678),status:Some(firered_data::StatusCondition::Poison),
            active:true,location:"Route1".into(),history:Default::default(),
        });
        g.pending_encounter=Some(("RATTATA".into(),3));g.pending_roamer=true;
        let mut input=InputState::new();input.begin_frame();g.update(&input);pump_encounter(&mut g);
        let b=g.battle.as_mut().unwrap();assert!(b.roamer);
        b.player.speed=1;b.enemy.speed=999;
        let pp=b.enemy.moves.clone();
        assert!(choose_move(&mut g,0));
        assert_eq!(g.battle.as_ref().unwrap().enemy.moves,pp,"RUN spends no move PP");
        finish_turn(&mut g);
        assert!(g.battle.is_none(),"actual flee script returned the field");
        let r=g.roamer.as_ref().unwrap();assert!(r.active);assert_eq!(r.hp,5);
        assert_eq!(r.status,Some(firered_data::StatusCondition::Poison));
        assert_ne!(r.location,"Route1","UpdateRoamerHPStatus relocates after MON_FLED");
        assert!(!g.dex_caught.iter().any(|name|name=="SUICUNE"));
        assert!(!g.roamer_battle);
        assert_eq!(g.battle_outcome,6);assert_eq!(g.vars.get("VAR_RESULT"),6);
    }

    /// Defeating or catching the beast deactivates it; a survive-scenario
    /// leaves it active with carried HP. All three outcomes relocate it.
    #[test]
    fn roamer_outcomes_track_decomp() {
        // Defeat: the win deactivates the roamer (SetRoamerInactive).
        let mut g = game_on("Route1", 10, 6);
        g.roamer = Some(firered_data::roamer::RoamerState {
            species: "SUICUNE".into(),
            level: firered_data::roamer::ROAMER_LEVEL,
            ivs: [0; 6],
            hp: 2,
            personality: None,
            status: None,
            active: true,
            location: "Route1".into(),
            history: Default::default(),
        });
        g.pending_encounter = Some(("RATTATA".into(), 3));
        g.pending_roamer = true;
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        if let Some(b) = g.battle.as_mut() {
            b.debug_weaken_enemies(2); // flow tests really win: player first, foe at 2
        }
        choose_move(&mut g, 0);
        finish_turn(&mut g);
        if g.battle.is_some() {
            run_battle_to_completion(&mut g);
        }
        let r = g.roamer.as_ref().unwrap();
        assert!(!r.active, "defeat deactivates the beast");
        assert!(!g.dex_caught.iter().any(|s| s == "SUICUNE"));
        assert!(!g.party.iter().any(|m| m.species == "SUICUNE"));

        // Catch: the beast joins, registers, and deactivates.
        let mut g = game_on("Route1", 10, 6);
        g.roamer = Some(firered_data::roamer::RoamerState {
            species: "SUICUNE".into(),
            level: firered_data::roamer::ROAMER_LEVEL,
            ivs: [0; 6],
            hp: firered_data::pokedex::Mon::new(&g.pokedex, "SUICUNE", 50, &["BUBBLE"]).max_hp,
            personality: None,
            status: None,
            active: true,
            location: "Route1".into(),
            history: Default::default(),
        });
        g.bag.add("MASTER_BALL", 1);
        g.pending_encounter = Some(("RATTATA".into(), 3));
        g.pending_roamer = true;
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        battle_bag_use(&mut g, "MASTER_BALL");
        if g.battle.is_some() {
            run_battle_to_completion(&mut g);
        }
        assert!(
            g.party.iter().any(|m| m.species == "SUICUNE"),
            "caught beast joins the party"
        );
        assert!(g.dex_caught.iter().any(|s| s == "SUICUNE"));
        assert!(!g.roamer.as_ref().unwrap().active, "catch deactivates");
    }

    #[test]
    fn init_roamer_uses_native_personality_then_packed_iv_draws() {
        let mut g = game_on("Route1", 10, 6);
        g.rng = firered_data::encounters::EncounterRng::new(0x1234_5678);
        g.vars.set("VAR_STARTER_MON", 2);
        g.init_roamer();
        let r = g.roamer.as_ref().unwrap();
        // Independent GBA LCG vector: five draws including location.
        assert_eq!(r.personality, Some(0x80a1_6e37));
        assert_eq!(r.ivs, [6, 3, 22, 0, 30, 0]);
        assert_eq!(r.location, "Route7");
        assert_eq!(g.rng.calls(), 5);
        assert_eq!(g.rng.state(), 0x633e_15dc);
    }

    #[test]
    fn init_roamer_reads_native_starter_choice_over_legacy_markers() {
        // GetStarterSpeciesById clamps out-of-range indices to BULBASAUR;
        // GetRoamerSpecies then selects ENTEI / RAIKOU / SUICUNE.
        for (choice, expected) in [(0, "ENTEI"), (1, "RAIKOU"),
                                  (2, "SUICUNE"), (3, "ENTEI"), (u16::MAX, "ENTEI")] {
            let mut g = game_on("Route1", 10, 6);
            g.story_flags.push("starter_chosen".into());
            g.story_flags.push("starter_CHARMANDER".into());
            g.vars.set("VAR_STARTER_MON", choice);
            g.init_roamer();
            let roamer = g.roamer.as_ref().unwrap();
            assert_eq!(roamer.species, expected, "native starter index {choice}");
            assert_eq!(roamer.level, 50);
            assert!(roamer.active);
        }
    }

    /// Map loads move the beast: warps always jump location sets
    /// (RoamerMoveToOtherLocationSet), history shifts every load.
    #[test]
    fn roamer_relocates_on_map_loads() {
        let mut g = game_on("Route1", 10, 6);
        g.story_flags.push("starter_SQUIRTLE".into());
        g.vars.set("VAR_STARTER_MON", 1);
        g.init_roamer();
        let r = g.roamer.as_ref().unwrap();
        assert_eq!(r.species, "RAIKOU", "squirtle pick => raikou");
        assert_eq!(r.level, 50);
        assert!(r.active);
        g.roamer.as_mut().unwrap().location = "Route10".into();
        g.roamer.as_mut().unwrap().update_history("Route10");
        // A warp load: the beast must leave the current set (Route10's).
        g.enter_map("Route2", 6, 52);
        let r = g.roamer.as_ref().unwrap();
        assert_ne!(r.location, "Route10", "warp jump leaves the set");
        assert_eq!(r.history[0], "Route2", "history holds the last load");
        assert_eq!(r.history[1], "Route10");
        // The encounter roll only bites on the beast's own map.
        let mut rng = firered_data::EncounterRng::new(3);
        assert!(!r.try_encounter("Route1", &mut rng));
        assert!(r.is_at(&r.location.clone()));
    }

    /// Vitamins add +10 effort to the chosen stat (items cap at 100) and
    /// stats recompute immediately (ITEM5 EV effects).
    #[test]
    fn vitamins_raise_effort_and_stats() {
        let mut g = game_on("Route1", 10, 6);
        g.bag.add("PROTEIN", 1);
        g.bag.add("HP_UP", 2);
        let atk_before = g.party[0].attack;
        // PROTEIN through the party target chooser (mon-targeted).
        let idx = g.bag.slots.iter().position(|(n, _)| n == "PROTEIN").unwrap();
        let msg = g.use_bag_item_on(idx, 0);
        assert!(msg.contains("base ATTACK"), "{}", msg);
        assert_eq!(g.party[0].evs[1], 10, "+10 effort");
        assert!(
            g.party[0].attack >= atk_before,
            "recompute keeps the stat sane"
        );
        assert!(g.bag.count("PROTEIN") == 0, "consumed");
        // HP_UP: +10 HP EV per use; a Lv5 lead gains +0 stat (ev/4 = 2 ->
        // small bump) but the effort value accumulates; at 100 further
        // vitamins refuse.
        let idx = g.bag.slots.iter().position(|(n, _)| n == "HP_UP").unwrap();
        g.use_bag_item_on(idx, 0);
        let idx = g.bag.slots.iter().position(|(n, _)| n == "HP_UP").unwrap();
        let msg = g.use_bag_item_on(idx, 0);
        assert!(msg.contains("base HP"), "{}", msg);
        assert_eq!(g.party[0].evs[0], 20);
        assert_eq!(g.bag.count("HP_UP"), 0);
        // Cap: stuff the EV to 100 and the next vitamin refuses.
        g.party[0].evs[0] = 100;
        g.bag.add("HP_UP", 1);
        let idx = g.bag.slots.iter().position(|(n, _)| n == "HP_UP").unwrap();
        let msg = g.use_bag_item_on(idx, 0);
        assert!(msg.contains("won't have any effect"), "{}", msg);
        assert_eq!(g.party[0].evs[0], 100, "no change");
        assert!(g.bag.count("HP_UP") == 1, "not consumed");
    }

    /// M824: `Cmd_getexp` runs at the *faint*, inside the battle — a trainer
    /// fight's first mon pays out while the second is still to come, and the
    /// message is the ROM's own line ("X gained N EXP. Points!").
    #[test]
    fn battle_exp_lands_at_the_faint() {
        let mut g = game_on("Route1", 10, 6);
        let gr = firered_data::Growth::load();
        let before = g.party[0].exp;
        // BUG_CATCHER_RICK fields WEEDLE 6 + CATERPIE 6.
        g.start_trainer_battle("BUG_CATCHER_RICK");
        assert!(g.battle.is_some(), "the fight starts");
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        // Drop the first foe and let the turn play out one step at a time.
        if let Some(b) = g.battle.as_mut() {
            b.debug_weaken_enemies(1);
        }
        choose_move(&mut g, 0);
        let mut exp_msg = None;
        for _ in 0..8000 {
            mash_frame(&mut g, GbButton::A);
            if let Some(b) = g.battle.as_ref() {
                if b.message.iter().any(|m| m.contains("EXP. Points!")) {
                    exp_msg = Some(b.message.clone());
                    break;
                }
            } else {
                break;
            }
        }
        let exp_msg = exp_msg.expect("the exp message shows in the battle's own box");
        let expected = gr.exp_gain(g.pokedex.species("WEEDLE").unwrap().exp_yield, 6) * 150 / 100;
        let b = g.battle.as_ref().unwrap();
        assert_eq!(
            b.debug_party_exp(0) - before,
            0,
            "the award message precedes the bar's landing: {:?}",
            exp_msg
        );
        assert!(
            exp_msg[0].contains("gained") || exp_msg[1].contains("gained"),
            "the ROM's own line: {exp_msg:?}"
        );
        for _ in 0..2000 {
            if g.battle.as_ref().is_some_and(|b|b.debug_party_exp(0)==before+expected && b.debug_phase_is_menu()) {break;}
            mash_frame(&mut g, GbButton::A);
        }
        assert_eq!(g.battle.as_ref().unwrap().debug_party_exp(0),before+expected,"the completed pass commits its award before another turn");
        // …and the second foe is still there: the fight goes on.
        assert!(
            g.battle.as_ref().map(|b| b.enemy.species.as_str()) == Some("CATERPIE"),
            "the next mon is out"
        );
        run_battle_to_completion(&mut g);
    }

    /// …and a *lost* battle keeps what was already earned: the exp landed at
    /// the faint, so only the evolutions wait for a won battle
    /// (`TryEvolvePokemon`'s `gBattleOutcome != B_OUTCOME_WON` gate).
    #[test]
    fn a_lost_battle_keeps_the_exp_it_earned() {
        let mut g = game_on("Route1", 10, 6);
        let before = g.party[0].exp;
        g.start_trainer_battle("BUG_CATCHER_RICK");
        assert!(g.battle.is_some(), "the fight starts");
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        march_to_menu(&mut g);
        if let Some(b) = g.battle.as_mut() {
            // Only the *first* foe is on its last legs: the second one has to
            // be able to finish the player off.
            b.enemy.hp = 1;
        }
        // Mash through the win's boxes until the second mon is out: the exp
        // for the first is already banked.
        let mut gained = 0;
        for _ in 0..16000 {
            mash_frame(&mut g, GbButton::A);
            let Some(b) = g.battle.as_ref() else { break };
            gained = b.debug_party_exp(0) - before;
            if gained > 0 && b.enemy.species == "CATERPIE" && b.debug_phase_is_menu() {
                break;
            }
        }
        assert!(gained > 0, "the first foe paid out");
        assert!(g.battle.as_ref().is_some_and(|b| b.enemy.species == "CATERPIE" && b.debug_phase_is_menu()),
            "the full EXP award and next send-out finish before arranging the loss");
        // Hand the rest to the foe: a one-HP, slow lead against a foe that
        // cannot be knocked out in one hit and hits back far too hard — with
        // no backup behind it (the starter is the whole party), the fight is
        // lost.
        if let Some(b) = g.battle.as_mut() {
            b.enemy.max_hp = 300;
            b.enemy.hp = 300;
            b.enemy.attack = 200;
            b.player.hp = 1;
            b.player.speed = 1;
        }
        run_battle_to_completion(&mut g);
        assert_eq!(g.battle_outcome, 2, "the fight was lost");
        assert_eq!(
            g.party[0].exp,
            before + gained,
            "a loss keeps the exp already earned"
        );
    }
