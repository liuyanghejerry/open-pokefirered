
    /// FRLG walk rhythm (event_object_movement.c sAnim_Go* +
    /// SetStepAnimHandleAlternation): one 16-frame step plays the step sprite
    /// for the leading 8 frames and the still sprite for the rest, alternating
    /// legs across steps; stopping settles on the still sprite and the rhythm
    /// keeps the leg — the next movement takes the other one, across the pause
    /// (M998 measured it; only a map load re-seats the sprite).
    #[test]
    fn walk_anim_frlg_rhythm() {
        // Clear runway: house 1F floor, walking east from (4,8). The spawn
        // faces down and this test is the *walk's* own rhythm: face east first
        // (a press that turns spends the turn beat first, M994 — the beat has
        // its own test).
        let mut g = game_on("PalletTown_PlayersHouse_1F", 4, 8);
        g.actor.set_facing(Direction::Right);
        let mut input = InputState::new();
        input.press(GbButton::Right);
        let mut frames: Vec<usize> = Vec::new();
        for _ in 0..33 {
            input.begin_frame();
            g.update(&input);
            frames.push(g.player_frame().0);
        }
        // East columns: still 2, walk legs 7/8.
        assert_eq!(&frames[0..8], &[7; 8], "step 1: leading leg");
        assert_eq!(&frames[8..16], &[2; 8], "step 1: still second half");
        assert_eq!(&frames[16..24], &[8; 8], "step 2: other leg");
        assert_eq!(&frames[24..32], &[2; 8], "step 2: still second half");

        // One step (leg A), a long standstill, then the same direction again:
        // the leg carries — the ROM's sprite stays paused on the still the step
        // left, which `SetStepAnimHandleAlternation` maps to the *other* leg
        // (:4747-4764; measured, docs/regression-m998 §1: a walk that led
        // `FRAME(3)` leaves command index 1, and the next movement starts on
        // index 2).
        let mut g = game_on("PalletTown_PlayersHouse_1F", 4, 8);
        g.actor.set_facing(Direction::Right); // the walk's own rhythm: no turn
        step(&mut g, GbButton::Right, 16); // one full step, no turn beat
        let mut input = InputState::new();
        for _ in 0..40 {
            input.begin_frame(); // idle grace, and then some
            g.update(&input);
        }
        assert_eq!(g.player_frame().0, 2, "standing still");
        assert!(g.walk_parity, "…with the step's leg spent");
        input.press(GbButton::Right);
        let mut frames: Vec<usize> = Vec::new();
        for _ in 0..8 {
            input.begin_frame();
            g.update(&input);
            frames.push(g.player_frame().0);
        }
        assert_eq!(&frames[0..8], &[8; 8], "the next walk leads with the other leg");
    }

    /// M998：**顶着墙踏步的腿与节奏**（ROM 实测表见 docs/regression-m998 §1）。
    /// `PlayerNotOnBikeCollide`（src/field_player_avatar.c:884-888）响一声
    /// `SE_WALL_HIT` 再走 `GetWalkInPlaceSlowMovementAction(dir)` 那个 32 帧的
    /// beat；按住不放时，一个 beat 刚跑完下一帧就以 `data[3] = 31` 重新起拍
    /// ——**beat 之间没有空档**（实测 `data[3]` 是 31→0 的连档）。姿势是
    /// `[步 ×16][still ×16]`，腿按 `SetStepAnimHandleAlternation`
    /// （:4747-4764）交替：beat 停在 still 上，那一半的索引（1 或 3）映射到
    /// **另一条腿**（实测：`cmd 2,3` → `cmd 0,1` → `cmd 2,3`）。
    #[test]
    fn holding_into_a_wall_alternates_the_bumps_legs() {
        let mut g = game_on("Route1", 10, 6);
        let (x, y) = g.actor.tile();
        let (dir, button) = [
            (Direction::Up, GbButton::Up, (x, y - 1)),
            (Direction::Down, GbButton::Down, (x, y + 1)),
            (Direction::Left, GbButton::Left, (x - 1, y)),
            (Direction::Right, GbButton::Right, (x + 1, y)),
        ]
        .into_iter()
        .find(|(d, _, (nx, ny))| g.map.is_blocked(*nx, *ny) && !g.facing_warp_tile(*d))
        .map(|(d, b, _)| (d, b))
        .expect("the spawn tile has a blocked neighbour");
        // Facing it already: the press walks into the wall at once (a turn would
        // spend M994's beat in front of the bump's own pose).
        g.actor.set_facing(dir);
        let (idle, leg_a, leg_b, _) = facing_frames(dir);
        let mut input = InputState::new();
        input.press(button);
        let mut drawn: Vec<usize> = Vec::new();
        let mut owed: Vec<u32> = Vec::new();
        for _ in 0..3 * BUMP_FRAMES {
            input.begin_frame();
            g.update(&input);
            drawn.push(g.player_frame().0);
            owed.push(g.bump_frames);
        }
        for beat in 0..3usize {
            let leg = if beat % 2 == 0 { leg_a } else { leg_b };
            let o = beat * BUMP_FRAMES as usize;
            assert_eq!(
                &drawn[o..o + 16],
                &[leg; 16],
                "beat {beat}: the step pose, on the roman's own alternation"
            );
            assert_eq!(&drawn[o + 16..o + 32], &[idle; 16], "beat {beat}: its still");
            assert_eq!(
                &owed[o..o + BUMP_FRAMES as usize],
                &(1..=BUMP_FRAMES).collect::<Vec<u32>>()[..],
                "beat {beat}: the beat's own clock, 1..=32 with no gap frame"
            );
        }
        assert_eq!(g.actor.tile(), (x, y), "pushing into it, not through it");
    }

    /// M998：**走一步撞上墙**时第一条腿。ROM 实测（docs/regression-m998 §1）：
    /// 走的那一步用 A 腿（`sAnim_Go*` 的 `FRAME(3)`，命令索引 0），落格时精灵
    /// 停在那一步的 still 上（索引 1）；撞墙的 beat 由
    /// `SetStepAnimHandleAlternation`（:4747-4764）把索引 1 映射成 2 ⇒ **B 腿**，
    /// 也就是"上一步没用过的那条腿"。端口按同一条规则：落格翻 parity，beat 直接
    /// 穿它。
    #[test]
    fn a_step_into_a_wall_hands_the_bump_the_other_leg() {
        // The bedroom the ROM measurement used: the probe's object-event coords
        // are the *map* coords plus the engine's `MAP_OFFSET` 7 (the ROM read
        // the player at (13,14) facing north with one free tile at (13,13) and
        // the wall at (13,12) — i.e. map (6,7) → (6,6), wall at (6,5), the NES
        // sign tile). Probe A of docs/regression-m998 §1 walked exactly this.
        let mut g = game_on("PalletTown_PlayersHouse_2F", 6, 7);
        let (dir, button, free) = (Direction::Up, GbButton::Up, (6, 6));
        assert!(!g.map.is_blocked(free.0, free.1), "the runway tile is free");
        assert!(g.map.is_blocked(6, 5), "and the wall beyond it");
        g.actor.set_facing(dir); // the walk's own rhythm: no turn beat
        let (idle, leg_a, leg_b, _) = facing_frames(dir);
        let mut input = InputState::new();
        input.press(button);
        let mut drawn: Vec<usize> = Vec::new();
        for _ in 0..16 + 2 * BUMP_FRAMES {
            input.begin_frame();
            g.update(&input);
            drawn.push(g.player_frame().0);
        }
        assert_eq!(g.actor.tile(), free, "the one step landed, the wall held");
        // The step: leg A for its first half, the still after (the ROM's
        // `cmd 0` = `FRAME(5)` for eight frames, then `cmd 1` = `FRAME(1)`).
        assert_eq!(&drawn[0..8], &[leg_a; 8], "the step leads with leg A");
        assert_eq!(&drawn[8..16], &[idle; 8], "…and rests on the still");
        // …and the two bump beats that follow take the other leg and alternate:
        // the ROM's own read of that step's landing is `cmd 2` = `FRAME(6)`
        // (leg B), then `cmd 3`, then back to `cmd 0`.
        assert_eq!(&drawn[16..32], &[leg_b; 16], "the bump leads with leg B");
        assert_eq!(&drawn[32..48], &[idle; 16], "still");
        assert_eq!(&drawn[48..64], &[leg_a; 16], "…and the next beat is back on A");
        assert_eq!(&drawn[64..80], &[idle; 16], "still");
    }

    #[test]
    fn facing_lock_keeps_scripted_player_and_npc_pushes_facing_forward() {
        use firered_data::movement::{Instruction, MovementSet, Dir};
        let seq = MovementSet::shared().sequence("IndigoPlateau_Exterior",
            "IndigoPlateau_Exterior_Movement_PushPlayerOutOfWay").unwrap().to_vec();
        assert!(seq.contains(&Instruction::FacingLocked(true)));
        for target in [None, Some(0)] {
            let mut g = game_on("PalletTown", 10, 10);
            g.script_lock = true;
            let before = MovementTask::tile_of(&g, target);
            g.movements.push(MovementTask::new(target, seq.clone()));
            for _ in 0..20 {
                idle_frames(&mut g, 1);
                let facing = target.map(|i| g.npcs[i].facing).unwrap_or(g.actor.facing());
                assert_eq!(facing, Direction::Right, "the push must not turn the sprite");
            }
            assert_eq!(MovementTask::tile_of(&g, target), (before.0 - 1, before.1));
            g.movements.push(MovementTask::new(target, vec![Instruction::Face(Dir::Down), Instruction::StepEnd]));
            idle_frames(&mut g, 2);
            assert_eq!(target.map(|i| g.npcs[i].facing).unwrap_or(g.actor.facing()), Direction::Down);
        }
    }

    #[test]
    fn facing_lock_does_not_trap_manual_walk_in_repeated_turn_beats() {
        let mut g = game_on("PalletTown", 10, 10);
        g.actor.set_facing(Direction::Up);
        g.player_facing_locked = true;
        step(&mut g, GbButton::Right, 24);
        assert!(g.actor.tile().0 > 10, "locked facing still permits walking");
        assert_eq!(g.actor.facing(), Direction::Up);
    }

    #[test]
    fn facing_lock_survives_separate_movement_tasks_until_unlock() {
        use firered_data::movement::{Instruction, Dir};
        let mut g = game_on("PalletTown", 10, 10);
        g.script_lock = true;
        g.actor.set_facing(Direction::Up);
        for seq in [vec![Instruction::FacingLocked(true), Instruction::StepEnd],
                    vec![Instruction::Face(Dir::Left), Instruction::StepEnd]] {
            g.movements.push(MovementTask::new(None, seq));
            idle_frames(&mut g, 2);
            assert_eq!(g.actor.facing(), Direction::Up);
        }
        g.movements.push(MovementTask::new(None, vec![Instruction::FacingLocked(false), Instruction::Face(Dir::Left), Instruction::StepEnd]));
        idle_frames(&mut g, 2);
        assert_eq!(g.actor.facing(), Direction::Left);
        g.player_facing_locked = true;
        g.enter_map("PalletTown", 10, 10);
        assert!(!g.player_facing_locked);
    }

    /// M998：连续两条脚本 `walk_in_place_*` 的腿也交替——每个 beat 是一步份的
    /// 交替（`SetStepAnimHandleAlternation`，:4747-4764），beat 之间不重置。
    #[test]
    fn consecutive_walk_in_place_beats_alternate_their_legs() {
        use firered_data::movement::{Dir,Instruction,Speed};
        let mut g=game_on("PalletTown_PlayersHouse_1F",4,8);g.script_lock_all=true;g.script_lock=true;
        assert!(g.queue_script_movement(MovementTask::new(None,vec![
            Instruction::WalkInPlace{dir:Dir::Down,speed:Speed::Slow},
            Instruction::WalkInPlace{dir:Dir::Down,speed:Speed::Slow},Instruction::StepEnd])));
        let mut drawn=Vec::new();
        for frame in 1..=64 {
            idle_frames(&mut g,1);drawn.push(g.player_frame().0);
            if frame==32 || frame==64 {assert_eq!(g.held_state(ObjectSlotOwner::Player),Some(HeldMovement::Finished));}
        }
        // Real ScriptMovement observes the previous callback's completion,
        // then issues the next held action. Each slow beat has 32 callbacks.
        let expected=[vec![3;16],vec![0;16],vec![4;16],vec![0;16]].concat();
        assert_eq!(drawn,expected,"native ScriptMovement keeps both complete beats");
    }

    /// M998：转向 beat 也花掉它用的那条腿。ROM 实测（docs/regression-m998 §1）：
    /// 停在上一步留下的索引 1 上，`PlayerTurnInPlace` 的 8 帧 beat 从索引 2
    /// （另一条腿）起，beat 结束停在索引 3 ⇒ 随后那一步又回到原来的腿。
    #[test]
    fn a_turn_beat_spends_the_leg_it_turned_with() {
        let mut g = game_on("PalletTown_PlayersHouse_1F", 4, 8);
        g.actor.set_facing(Direction::Right); // a step, no turn beat
        step(&mut g, GbButton::Right, 16);
        assert!(g.walk_parity, "the step spent leg A");
        idle_frames(&mut g, 20);
        assert!(g.walk_parity, "…and a standstill keeps it");
        assert_eq!(g.actor.facing(), Direction::Right, "still facing the walk");

        // A press the other way: the turn beat wears the step's spent leg (B),
        // then the walk that follows takes leg A again.
        let (down_idle, down_a, down_b, _) = facing_frames(Direction::Down);
        let mut down = InputState::new();
        down.press(GbButton::Down);
        let mut drawn = Vec::new();
        for _ in 0..TURN_BEAT_FRAMES as usize {
            down.begin_frame();
            g.update(&down);
            drawn.push(g.player_frame().0);
        }
        assert_eq!(&drawn[0..4], &[down_b; 4], "the turn beat turns on leg B");
        assert_eq!(&drawn[4..8], &[down_idle; 4], "…then stands on the still");
        assert_eq!(g.turn_beat, TURN_BEAT_FRAMES, "eight frames owed, eight paid");
        assert!(g.walk_parity, "the beat has not handed the leg over yet");
        // The ninth frame: the beat is spent, it hands the walk the other leg,
        // and the step starts on that same frame with it.
        let mut walked = Vec::new();
        for frame in 0..8 {
            down.begin_frame();
            g.update(&down);
            assert_eq!(g.turn_beat, 0, "frame {frame}: the beat is spent");
            assert!(!g.walk_parity, "frame {frame}: and stays the step's");
            walked.push(g.player_frame().0);
        }
        assert_eq!(&walked[0..8], &[down_a; 8], "the step takes the other leg");
    }

    /// M998：**地图加载**才是把节奏收回 A 腿的那件事（`InitObjectEventStates`
    /// 让精灵重新落在单帧的 face 动画上，命令索引 0 正是
    /// `SetStepAnimHandleAlternation` 不重映射的那个，:4747-4764）；站着不动
    /// 不会（上面两条测试）。
    #[test]
    fn a_map_load_puts_the_walk_rhythm_back_on_leg_a() {
        let mut g = game_on("PalletTown_PlayersHouse_1F", 4, 8);
        g.actor.set_facing(Direction::Right);
        step(&mut g, GbButton::Right, 16);
        assert!(g.walk_parity, "a step spent leg A");
        g.enter_map("PalletTown_PlayersHouse_1F", 4, 8);
        assert!(!g.walk_parity, "a map load re-seats the sprite");
        g.actor.set_facing(Direction::Right);
        let (_, leg_a, _, _) = facing_frames(Direction::Right);
        let mut input = InputState::new();
        input.press(GbButton::Right);
        let mut frames: Vec<usize> = Vec::new();
        for _ in 0..8 {
            input.begin_frame();
            g.update(&input);
            frames.push(g.player_frame().0);
        }
        assert_eq!(&frames[0..8], &[leg_a; 8], "the first walk off it is leg A");
    }

    /// M994: the on-foot turn beat — `CheckMovementInputNotOnBike`'s
    /// TURN_DIRECTION arm (src/field_player_avatar.c:456-473) →
    /// `PlayerNotOnBikeTurningInPlace` (:480-483) → `PlayerTurnInPlace`
    /// (:900-903) = `PlayerSetAnimId(GetWalkInPlaceFastMovementAction(dir), 1)`.
    /// That beat is `InitMoveInPlace(..., 8)` (src/event_object_movement.c:
    /// 6209-6231) on `sAnim_GoFast*` = `FRAME(step, 4), FRAME(still, 4)`
    /// (:209-215): eight frames of [step ×4][still ×4], the facing taken on the
    /// first, no pixel crossed. The step starts on the frame the pad is read
    /// again — the ninth, eight frames after a same-direction walk's first
    /// pixel (the port reads its input on the frame it steps, so the two
    /// accounts line up: the ROM's press frame moves a pixel too, its walk
    /// action's own Step0 doing the first one).
    #[test]
    fn a_turn_from_standing_pays_the_fast_beat_before_the_step() {
        // The same-direction baseline: the frame the pad is read steps.
        let mut g = game_on("PalletTown", 10, 10);
        g.actor.set_facing(Direction::Down);
        let mut down = InputState::new();
        down.press(GbButton::Down);
        let y0 = g.actor.py();
        down.begin_frame();
        g.update(&down);
        assert_eq!(g.actor.py(), y0 + 1.0, "the same direction steps at once");

        // A direction the player does not face: the facing takes the pad on
        // the first frame and the pixels wait the beat out.
        let mut g = game_on("PalletTown", 10, 10);
        g.actor.set_facing(Direction::Down);
        let (idle, leg, _, _) = facing_frames(Direction::Left);
        let (px0, py0) = (g.actor.px(), g.actor.py());
        let mut left = InputState::new();
        left.press(GbButton::Left);
        let mut drawn = Vec::new();
        let mut stepped = 0;
        for frame in 1..=(TURN_BEAT_FRAMES + STEP) as usize {
            left.begin_frame();
            g.update(&left);
            assert_eq!(g.actor.facing(), Direction::Left, "frame {frame}: the facing");
            drawn.push(g.player_frame().0);
            if stepped == 0 && g.actor.px() != px0 {
                stepped = frame;
            }
        }
        assert_eq!(stepped, 1 + TURN_BEAT_FRAMES as usize, "the step's first frame");
        assert_eq!(&drawn[0..4], &[leg; 4], "the beat's step pose ×4");
        assert_eq!(&drawn[4..8], &[idle; 4], "…and its still ×4");
        assert_eq!((g.actor.px(), g.actor.py()), (px0 - MT as f32, py0), "one tile west");
        assert_eq!(g.actor.tile(), (9, 10), "…on the ninth frame plus sixteen");
        assert_eq!(g.turn_beat, 0, "the beat is over");
    }

    /// A *tap* of a new direction: the beat is a held movement, so it plays its
    /// eight frames out with the pad long released (`TryInterruptObjectEventSpecialAnim`,
    /// src/field_player_avatar.c:146-171 — nothing short of the action's own end
    /// clears it), and the player then stands facing the direction the tap took,
    /// with no pixel crossed. The pad is read afresh after it: holding the same
    /// direction again walks at once — the turn was paid.
    #[test]
    fn a_tapped_turn_stands_facing_the_pad_without_stepping() {
        let mut g = game_on("PalletTown", 10, 10);
        let (px0, py0) = (g.actor.px(), g.actor.py());
        let (idle, leg, _, _) = facing_frames(Direction::Left);
        let mut input = InputState::new();
        input.press(GbButton::Left);
        let mut drawn = Vec::new();
        for frame in 1..=1 + TURN_BEAT_FRAMES {
            if frame == 2 {
                input.release(GbButton::Left); // one frame of pad is the tap
            }
            input.begin_frame();
            g.update(&input);
            drawn.push(g.player_frame().0);
        }
        assert_eq!(g.actor.facing(), Direction::Left, "the facing took the tap");
        assert_eq!((g.actor.px(), g.actor.py()), (px0, py0), "no pixel crossed");
        assert_eq!(g.actor.tile(), (10, 10));
        assert_eq!(&drawn[0..4], &[leg; 4], "the beat plays out in full");
        assert_eq!(&drawn[4..8], &[idle; 4], "…released pad and all");
        assert_eq!(g.turn_beat, 0, "…and is over");

        let mut again = InputState::new();
        again.press(GbButton::Left);
        again.begin_frame();
        g.update(&again);
        assert_eq!(g.turn_beat, 0, "facing the pad: no second beat");
        assert_eq!(g.actor.px(), px0 - 1.0, "the walk starts on that frame");
    }

    /// The beat swallows the whole pad: a direction changed *inside* it is not
    /// the interruptible walk-in-place family (`TryInterruptObjectEventSpecialAnim`,
    /// src/field_player_avatar.c:146-171 — the band it may cancel is 0x21-0x24,
    /// the *slow* collide family, and the fast ids are 0x29-0x2C), so the beat
    /// holds its facing and its eight frames. The frame after it is a fresh pad
    /// read, and a direction the player still does not face is `TURN_DIRECTION`
    /// again (:462-466): a second beat, then the walk.
    #[test]
    fn the_turn_beat_swallows_a_direction_change_and_the_next_read_turns_again() {
        let mut g = game_on("PalletTown", 10, 10);
        let (px0, py0) = (g.actor.px(), g.actor.py());
        let mut left = InputState::new();
        left.press(GbButton::Left);
        left.begin_frame();
        g.update(&left);
        assert_eq!(g.actor.facing(), Direction::Left, "the beat takes the pad");
        assert_eq!(g.turn_beat, 1, "…on its first frame");
        let mut right = InputState::new();
        right.press(GbButton::Right);
        for frame in 2..=TURN_BEAT_FRAMES {
            right.begin_frame();
            g.update(&right);
            assert_eq!(g.actor.facing(), Direction::Left, "frame {frame}: the beat holds");
            assert_eq!((g.actor.px(), g.actor.py()), (px0, py0), "…and the pixels");
        }
        assert_eq!(g.turn_beat, TURN_BEAT_FRAMES, "eight frames owed, eight paid");
        right.begin_frame();
        g.update(&right);
        assert_eq!(g.actor.facing(), Direction::Right, "the fresh pad turns at once");
        assert_eq!(g.turn_beat, 1, "…into a fresh beat");
        assert_eq!(g.actor.px(), px0, "still no pixel");
        for _ in 0..TURN_BEAT_FRAMES - 1 {
            right.begin_frame();
            g.update(&right);
        }
        assert_eq!(g.turn_beat, TURN_BEAT_FRAMES);
        assert_eq!(g.actor.px(), px0, "the second beat plays out too");
        right.begin_frame();
        g.update(&right);
        assert_eq!(g.turn_beat, 0, "…and is over");
        assert_eq!(g.actor.px(), px0 + 1.0, "the walk starts on the frame after it");
    }

    /// The `runningState != MOVING` half of the dispatch
    /// (src/field_player_avatar.c:463): the beat is a *stander's*. The pad is
    /// dead while a step runs (`TryInterruptObjectEventSpecialAnim` swallows
    /// it), so a direction changed mid-step is read on the frame after its last
    /// pixel — a frame where the walk's own MOVING still stands — and takes the
    /// walk branch with no beat at all.
    #[test]
    fn the_frame_after_a_step_takes_a_new_direction_without_the_beat() {
        let mut g = game_on("PalletTown", 10, 10);
        g.actor.set_facing(Direction::Up);
        let mut up = InputState::new();
        up.press(GbButton::Up);
        for _ in 0..STEP {
            up.begin_frame();
            g.update(&up);
        }
        assert_eq!(g.actor.tile(), (10, 9), "one full step north");
        let mut left = InputState::new();
        left.press(GbButton::Left);
        left.begin_frame();
        g.update(&left);
        assert_eq!(g.actor.facing(), Direction::Left, "the turn takes the pad");
        assert_eq!(g.turn_beat, 0, "…without a beat");
        assert_eq!(g.actor.px(), 10.0 * MT as f32 - 1.0, "the step starts at once");
    }

    /// The player's scripted `walk_in_place_*` draws the walk anim, not the
    /// field's standing frame: `InitMoveInPlace` (src/event_object_movement.c:
    /// 6133-6140) unpauses it for the action's own frames, so every family is
    /// the [step][still] halves of its own beat — 32/16/8/4 frames
    /// (`Speed::in_place_frames`, the `walk_in_place_*` rows at :6161-6256) —
    /// the leg being the one the walk rhythm is on (`walk_parity`, the
    /// alternation `SetStepAnimHandleAlternation` models, :4747-4764). A beat
    /// off a map load leads leg A — the sprite there sits on the single-frame
    /// face anim, whose command index 0 the mapping leaves alone — and it hands
    /// the next movement the other leg when its clock runs out (M998 §1).
    #[test]
    fn the_players_scripted_walk_in_place_wears_the_walk_anim() {
        use firered_data::movement::{Dir, Instruction, Speed};
        // Down's sheet frames: still 0, legs 3/4 (`facing_frames`).
        for (speed, total, step_len) in [
            (Speed::Slow, 32u32, 16usize),
            (Speed::Normal, 16, 8),
            (Speed::Fast, 8, 4),
            (Speed::Faster, 4, 2),
        ] {
            let mut g = game_on("PalletTown_PlayersHouse_1F", 4, 8);
            g.movements.push(MovementTask::new(
                None,
                vec![
                    Instruction::WalkInPlace {
                        dir: Dir::Down,
                        speed,
                    },
                    Instruction::StepEnd,
                ],
            ));
            let mut drawn = Vec::new();
            for _ in 0..total {
                idle_frames(&mut g, 1);
                drawn.push(g.player_frame().0);
            }
            // The beat wears the walk rhythm's parity — leg A (3) off this
            // fresh map load, nothing has spent it — and its still is 0: the
            // same halves a walking step draws, with no pixel crossed.
            assert_eq!(
                &drawn[..step_len],
                vec![3; step_len].as_slice(),
                "{speed:?}: the step pose for the beat's first half (leg A: the \
                 beat wears the walk rhythm's parity)"
            );
            assert_eq!(
                &drawn[step_len..],
                vec![0; total as usize - step_len].as_slice(),
                "{speed:?}: the still for the rest"
            );
            assert_eq!(g.actor.tile(), (4, 8), "{speed:?}: stepping on the spot");
        }
    }

    /// Task_DoorWarp visuals: the door tile animates open (4f closed + three
    /// 4f open frames), stays fully open through the walk-in (which plays the
    /// WALK_NORMAL_UP walk frames), closes behind the hidden player, then the
    /// fade ritual. The Pallet door metatile must resolve to an anim sheet.
    #[test]
    fn sliding_door_script_open_sounds_but_close_is_silent() {
        let mut g = game_on("CeladonCity", 34, 22);
        let tile = g.events.warps.iter().find_map(|w| {
            let id = GameMap::block_metatile_id(g.map.block_at(w.x, w.y));
            firered_data::door_anim(id).filter(|d| d.sliding).map(|_|(w.x,w.y))
        }).expect("original Celadon sliding door");
        assert_eq!(tile, (34, 21));
        let opening_frame = g.sfx.frame() + 1;
        g.run_stmt_stub("opendoor", vec!["34", "21"]);
        let sounds = g.sfx.names_on(opening_frame);
        assert!(sounds.contains(&"SE_SLIDING_DOOR"));
        assert!(!sounds.contains(&"SE_DOOR"));
        let close_start = g.sfx.frame() + 1;
        g.run_stmt_stub("closedoor", vec!["34", "21"]);
        for frame in close_start..=g.sfx.frame() {
            let close_sounds = g.sfx.names_on(frame);
            assert!(!close_sounds.contains(&"SE_DOOR") && !close_sounds.contains(&"SE_SLIDING_DOOR"), "ScrCmd_closedoor starts no SE");
        }
    }

    #[test]
    fn sliding_door_entry_and_default_exit_use_native_sound() {
        let mut g = game_on("CeladonCity", 34, 22);
        let tile = g.events.warps.iter().find_map(|w| {
            let id = GameMap::block_metatile_id(g.map.block_at(w.x, w.y));
            firered_data::door_anim(id).filter(|d| d.sliding).map(|_|(w.x,w.y))
        }).expect("sliding city door");
        g.teleport(tile.0, tile.1 + 1); g.set_player_facing(Direction::Up);
        let trigger = g.sfx.frame() + 1;
        step(&mut g, GbButton::Up, 1);
        assert!(g.sfx.names_on(trigger).contains(&"SE_SLIDING_DOOR"));
        assert!(!g.sfx.names_on(trigger).contains(&"SE_DOOR"));

        g.enter_map("CeladonCity", tile.0, tile.1);
        let mut w = WarpAnim { kind: WarpKind::Fade, stage: 0, frame: 0,
            door: tile, dest: ("CeladonCity".into(), tile.0, tile.1), dest_warp_id: 0, offset: (0, 0), forest: None, weather_fade: None };
        g.start_default_warp_exit(&mut w, "MAP_TYPE_INDOOR");
        g.warp_anim = Some(w);
        idle_frames(&mut g, 1); // Task_ExitDoor case 5 starts the wipe.
        let sound_frame = g.sfx.frame() + 25;
        idle_frames(&mut g, 24);
        assert!(!g.sfx.names_on(sound_frame - 1).contains(&"SE_SLIDING_DOOR"));
        idle_frames(&mut g, 1);
        assert!(g.sfx.names_on(sound_frame).contains(&"SE_SLIDING_DOOR"));
        idle_frames(&mut g, 120);
        assert_eq!(g.actor.tile(), (tile.0, tile.1 + 1));
        assert!(g.warp_anim.is_none() && !g.script_lock_all);
    }

    #[test]
    fn default_warp_exit_script_held_walk_does_not_trigger_a_field_warp() {
        let mut g = game_on("PalletTown_PlayersHouse_1F", 4, 7);
        g.freeze_rope_field();
        g.start_warp_exit_walk(Direction::Down);
        idle_frames(&mut g, 40);
        assert_eq!(g.actor.tile(), (4, 8));
        assert_eq!(g.map.name(), "PalletTown_PlayersHouse_1F");
        assert!(g.warp_anim.is_none(), "locked held movement does not run ProcessPlayerFieldInput");
    }

    #[test]
    fn default_warp_exit_cave_waits_for_weather_and_walks_facing() {
        let mut g = game_on("Route4", 24, 5);
        let tile = g.events.warps.iter().find_map(|warp|
            (virtual_grid_behavior(&g.map, &g.events, &g.registry, warp.x, warp.y) == MB_CAVE_DOOR)
                .then_some((warp.x, warp.y))).expect("Route4 native cave door");
        g.teleport(tile.0, tile.1); g.set_player_facing(Direction::Left);
        let mut w = WarpAnim { kind: WarpKind::Fade, stage: 0, frame: 0,
            door: tile, dest: ("Route4".into(), tile.0, tile.1), dest_warp_id: 0, offset: (0, 0), forest: None, weather_fade: None };
        g.start_default_warp_exit(&mut w, "MAP_TYPE_UNDERGROUND");
        assert_eq!(g.fade_color, (1.0, 1.0, 1.0));
        if let WarpKind::DefaultExit { fade, .. } = &mut w.kind {
            while fade.active() { fade.tick(); }
        }
        g.advance_warp(&mut w);
        assert_eq!(g.held_state(ObjectSlotOwner::Player), None, "weather still gates movement");
        assert_eq!(g.actor.tile(), tile);
        g.teleport_weather_palette_state = 0;
        g.advance_warp(&mut w);
        assert_eq!(g.held_state(ObjectSlotOwner::Player), Some(HeldMovement::Running));
        g.warp_anim = Some(w);
        for _ in 0..50 {
            if g.warp_anim.is_none() { break; }
            idle_frames(&mut g, 1);
        }
        assert_eq!(g.actor.tile(), (tile.0 - 1, tile.1));
        assert!(g.warp_anim.is_none() && !g.script_lock_all);
        assert_eq!(g.held_state(ObjectSlotOwner::Player), Some(HeldMovement::Finished), "NonAnimDoor does not clear the finished action");
        idle_frames(&mut g, 1);
        assert_eq!(g.held_state(ObjectSlotOwner::Player), None, "ordinary field controller clears it on its next frame");
    }

    #[test]
    fn mt_moon_east_exit_initializes_south_facing_before_cave_exit_walk() {
        let mut g = game_on("MtMoon_B1F", 45, 5);
        g.enter_map("MtMoon_B1F", 45, 5);
        idle_frames(&mut g, 60);
        g.set_player_facing(Direction::Up);
        // Actual source warp7 -> Route4 warp1 (32,5), followed by the
        // destination CAVE_DOOR's original held walk, not a debug relocation.
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "Route4");
        assert_eq!(g.actor.tile(), (32, 6),
            "GetAdjustedInitialDirection faces south before Task_ExitNonAnimDoor");
        assert_eq!(g.actor.facing(), Direction::Down);
        assert_eq!(g.actor.movement_direction(), Direction::Down);
        assert!(!g.map.is_blocked(32, 6));
        assert!(g.warp_anim.is_none() && !g.script_lock_all);
        assert_eq!(g.location_warp_id, 1);
    }

    #[test]
    fn native_map_loader_initial_facing_uses_arrival_tiles_and_keeps_ladder_direction() {
        let mut g = game_on("Route1", 10, 6);
        for (map, x, y, behavior, expected) in [
            ("Route4", 32, 5, MB_CAVE_DOOR, Direction::Down),
            ("PalletTown", 6, 7, MB_WARP_DOOR, Direction::Down),
            ("CeladonCity_GameCorner", 9, 13, MB_SOUTH_ARROW_WARP, Direction::Up),
            ("MtMoon_B1F", 3, 3, 0x61, Direction::Left),
        ] {
            g.set_player_facing(Direction::Left);
            g.enter_map(map, x, y);
            assert_eq!(g.map.behavior_at(x, y), behavior, "native arrival tile {map}");
            assert_eq!(g.actor.facing(), expected, "GetAdjustedInitialDirection at {map}");
            assert_eq!(g.actor.movement_direction(), expected);
            let face_anim = match expected {
                Direction::Down => 0, Direction::Up => 1,
                Direction::Left => 2, Direction::Right => 3,
            };
            assert_eq!(g.player_animation.number, face_anim,
                "InitPlayerAvatar/ObjectEventTurn initializes the arrival sprite at {map}");
        }
        g.set_player_facing(Direction::Left);
        g.enter_map("Route1", 10, 6);
        assert_eq!(g.actor.facing(), Direction::Down, "ordinary local loads default south");
    }

    #[test]
    fn whiteout_map_loader_uses_explicit_north_initial_avatar_direction() {
        let mut g = game_on("Route1", 10, 6);
        g.set_player_facing(Direction::Left);
        g.do_whiteout();
        assert!(g.whiteout_text.is_some());
        assert_eq!(g.actor.facing(), Direction::Up,
            "CB2_WhiteOut initializes the avatar north before its recovery task");
        assert_eq!(g.actor.movement_direction(), Direction::Up);
        assert_eq!(g.player_animation.number, 1, "whiteout avatar starts with north face animation");
    }

    // Story fixtures explicitly supply the native current-tile stair input.
    // This does not alter step(), which must still permit walking onto stairs
    // and releasing without triggering a warp.
    fn climb_current_stair(g:&mut FireRedGame) {
        let (x,y)=g.actor.tile();
        let button=match g.map.behavior_at(x,y) {
            MB_UP_RIGHT_STAIR_WARP|MB_DOWN_RIGHT_STAIR_WARP=>GbButton::Right,
            MB_UP_LEFT_STAIR_WARP|MB_DOWN_LEFT_STAIR_WARP=>GbButton::Left,
            behavior=>panic!("not a directional stair: {} ({x},{y}) {behavior:#x}",g.map.name()),
        };
        step(g,button,STEP);
    }

    #[test]
    fn directional_stair_entry_requires_current_tile_and_native_facing_gate() {
        let mut g=game_on("CeladonCity_Condominiums_1F",3,2);
        assert_eq!(g.map.behavior_at(4,2),MB_UP_RIGHT_STAIR_WARP);
        g.set_player_facing(Direction::Right);
        let mut input=InputState::new();input.begin_frame();input.press(GbButton::Right);
        g.update(&input);
        assert!(g.warp_anim.is_none(),"TryArrowWarp examines the current tile, not the adjacent staircase");
        input.release(GbButton::Right);
        for _ in 0..40 {input.begin_frame();g.update(&input);}
        assert_eq!(g.actor.tile(),(4,2));
        assert!(g.warp_anim.is_none(),"stairs are not TryStartWarpEventScript standing warps; release prevents entry");
        input.begin_frame();input.press(GbButton::Right);g.update(&input);
        let warp=g.warp_anim.as_ref().expect("same-facing held input on current stairs starts task");
        assert!(matches!(warp.kind,WarpKind::Stairs {..}),"TryArrowWarp uses DoStairWarp");
        assert_eq!(warp.dest.0,"CeladonCity_Condominiums_2F");
        assert_eq!(g.actor.tile(),(4,2));
        let mut other=game_on("CeladonCity_Condominiums_1F",4,2);
        other.set_player_facing(Direction::Down);
        let mut input=InputState::new();input.begin_frame();input.press(GbButton::Right);other.update(&input);
        assert!(other.warp_anim.is_none(),"native held input first requires matching player facing");
        let mut walking=game_on("CeladonCity_Condominiums_1F",4,2);
        walking.set_player_facing(Direction::Down);walking.walk_moving=true;
        let mut input=InputState::new();input.begin_frame();input.press(GbButton::Right);
        walking.update(&input);
        assert_eq!(walking.actor.tile(),(4,2));assert!(!walking.actor.is_moving());
        assert_eq!(walking.actor.facing(),Direction::Right);
        assert!(walking.warp_anim.is_none(),"stair collision faces a moving avatar before field input can warp");
        input.begin_frame();walking.update(&input);
        assert!(matches!(walking.warp_anim.as_ref().unwrap().kind,WarpKind::Stairs {..}));

    }

    /// Controlled Task_StairWarp destinations, not a claim that these maps
    /// have connecting staircase events. WarpFadeOutScreen uses map headers.
    #[test]
    fn directional_stair_fade_uses_native_cave_preview_override() {
        for (destination,visited,color) in [
            ("MtMoon_1F",false,(0.0,0.0,0.0)),
            ("MtMoon_1F",true,(0.0,0.0,0.0)),
            ("UndergroundPath_NorthSouthTunnel",false,(0.0,0.0,0.0)),
            ("RocketHideout_B1F",false,(0.0,0.0,0.0)),
            ("NavelRock_1F",false,(1.0,1.0,1.0)),
            ("CeladonCity_Condominiums_2F",false,(0.0,0.0,0.0)),
        ] {
            let mut g=game_on("CeladonCity_Condominiums_1F",4,2);
            g.set_player_facing(Direction::Right);
            if visited {g.flags.set("FLAG_WORLD_MAP_MT_MOON_1F");}
            let mut event=g.events.warp_at(4,2).unwrap().clone();
            event.dest_map_name=Some(destination.into());event.dest_warp_id=0;
            g.start_stair_warp(&event,MB_UP_RIGHT_STAIR_WARP);
            let mut w=g.warp_anim.take().unwrap();
            for _ in 0..13 {g.advance_warp(&mut w);}
            assert_eq!(w.stage,3);
            assert_eq!(g.fade_color,color,"native fade into {destination}, visited={visited}");
        }
    }

    #[test]
    fn cave_entry_walks_onto_current_tile_and_uses_do_warp() {
        for facing in [Direction::Up,Direction::Down] {
            let mut g=game_on("Route4",19,6);
            assert_eq!(g.map.behavior_at(19,5),MB_CAVE_DOOR);
            assert!(!g.map.is_blocked(19,5),"original non-animated cave entrance is walkable");
            g.set_player_facing(facing);
            let mut input=InputState::new();input.begin_frame();input.press(GbButton::Up);
            g.update(&input);
            assert!(g.warp_anim.is_none(),"TryDoorWarp only handles 0x69, initial face={facing:?}");
            if facing==Direction::Up {assert!(g.actor.is_moving());}
            for _ in 0..64 {
                input.begin_frame();g.update(&input);
                if g.warp_anim.is_some() {break;}
            }
            let w=g.warp_anim.as_ref().expect("standing on original 0x60 starts DoWarp");
            assert!(matches!(w.kind,WarpKind::Fade),"no animated door open/close at cave mouth");
            assert_eq!(g.actor.tile(),(19,5));assert_eq!(w.dest.0,"MtMoon_1F");
            input.release(GbButton::Up);pump_warp(&mut g);assert_eq!(g.map.name(),"MtMoon_1F");
        }
    }

    #[test]
    fn cave_preview_arrival_captures_visit_flag_before_map_scripts() {
        for visited in [false,true] {
            let mut g=game_on("Route4",19,5);
            if visited {g.flags.set("FLAG_WORLD_MAP_MT_MOON_1F");}
            let event=g.events.warp_at(19,5).unwrap().clone();
            g.start_fade_warp(&event);
            let mut w=g.warp_anim.take().unwrap();
            for _ in 0..16 {g.advance_warp(&mut w);}
            let WarpKind::CavePreview {task}=w.kind else {panic!("original cave preview callback")};
            assert_eq!(task.duration,if visited {40} else {120});
            assert_eq!(task.screen.map_section,"MAPSEC_MT_MOON");
            assert_eq!(g.map.name(),"MtMoon_1F");
            g.warp_anim=Some(w);
            let tile=g.actor.tile();
            let mut input=InputState::new();input.begin_frame();input.press(GbButton::Right);
            for _ in 0..60 {g.update(&input);input.begin_frame();assert_eq!(g.actor.tile(),tile);}
            input.release(GbButton::Right);pump_warp(&mut g);
            assert!(!g.script_lock,"normal cave exit callback releases controls");
        }
    }

    #[test]
    fn flash_exit_original_spa_exit_finishes_before_white_field_arrival() {
        let mut g=game_on("OneIsland_KindleRoad_EmberSpa",13,36);
        let event=g.events.warp_at(13,36).unwrap().clone();
        assert_eq!(event.dest_map_name.as_deref(),Some("OneIsland_KindleRoad"));
        g.start_fade_warp(&event);let mut w=g.warp_anim.take().unwrap();
        for _ in 0..16 {g.advance_warp(&mut w);}
        assert_eq!(g.map.name(),"OneIsland_KindleRoad");
        assert!(matches!(w.kind,WarpKind::FlashExit {..}));
        let tile=g.actor.tile();g.warp_anim=Some(w);
        let mut input=InputState::new();input.begin_frame();input.press(GbButton::B);input.press(GbButton::Right);
        for _ in 0..37 {
            g.update(&input);input.begin_frame();
            assert!(matches!(g.warp_anim.as_ref().unwrap().kind,WarpKind::FlashExit {..}));
            assert_eq!(g.actor.tile(),tile);assert!(g.script_lock);
        }
        g.update(&input);
        assert!(matches!(g.warp_anim.as_ref().unwrap().kind,WarpKind::DefaultExit {..}));
        assert_eq!(g.fade_color,(1.0,1.0,1.0));
        input.release(GbButton::B);input.release(GbButton::Right);pump_warp(&mut g);
        assert_eq!(g.map.name(),"OneIsland_KindleRoad");assert!(!g.script_lock);
    }

    #[test]
    fn flash_exit_defers_forest_task_until_field_callback_returns() {
        let mut g=game_on("OneIsland_KindleRoad_EmberSpa",13,36);
        let event=g.events.warp_at(13,36).unwrap().clone();g.start_fade_warp(&event);
        let mut w=g.warp_anim.take().unwrap();
        // Source-condition fixture: an underground-to-forest pair must finish
        // CB2_DoChangeMap before the field's case12 creates its forest task.
        let forest=crate::map_preview::ForestPreviewTask::new(
            firered_data::map_preview::screen_for_map("ViridianForest").unwrap(),false);
        g.enter_map("ViridianForest",7,7);
        g.start_destination_transition(&mut w,"MAP_TYPE_UNDERGROUND",None,Some(forest));
        for _ in 0..38 {g.advance_warp(&mut w);assert_eq!(w.forest.unwrap().phase,0);}
        assert!(matches!(w.kind,WarpKind::DefaultExit {..}));
        g.advance_warp(&mut w);assert_eq!(w.forest.unwrap().phase,1);
        g.warp_anim=Some(w);pump_warp(&mut g);assert!(!g.script_lock);
    }

    #[test]
    fn flash_enter_without_preview_uses_original_spa_entrance() {
        let mut g=game_on("OneIsland_KindleRoad",15,58);
        let event=g.events.warp_at(15,58).unwrap().clone();
        assert_eq!(event.dest_map_name.as_deref(),Some("OneIsland_KindleRoad_EmberSpa"));
        g.start_fade_warp(&event);let mut w=g.warp_anim.take().unwrap();
        for _ in 0..16 {g.advance_warp(&mut w);}
        assert_eq!(g.map.name(),"OneIsland_KindleRoad_EmberSpa");
        assert!(matches!(w.kind,WarpKind::FlashEnter {..}),"no preview: original type-pair flash task precedes field callback");
        assert!(w.forest.is_none());
        let tile=g.actor.tile();g.warp_anim=Some(w);
        let mut input=InputState::new();input.begin_frame();input.press(GbButton::B);input.press(GbButton::Right);
        for _ in 0..27 {
            g.update(&input);input.begin_frame();
            assert!(matches!(g.warp_anim.as_ref().unwrap().kind,WarpKind::FlashEnter {..}));
            assert_eq!(g.actor.tile(),tile);assert!(g.script_lock);
        }
        g.update(&input);
        assert!(matches!(g.warp_anim.as_ref().unwrap().kind,WarpKind::DefaultExit {..}));
        input.release(GbButton::B);input.release(GbButton::Right);pump_warp(&mut g);
        assert_eq!(g.map.name(),"OneIsland_KindleRoad_EmberSpa");assert!(!g.script_lock);
    }

    #[test]
    fn forest_background_uses_original_weather_gamma_palette() {
        let g=game_on("ViridianForest",29,62);
        let expected=include_bytes!("../../../../../assets/weather/viridian-faded.gbapal");
        let tile=g.map.metatile(GameMap::block_metatile_id(g.map.block_at(29,60))).unwrap();
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
        g.draw_half(&mut fb,&g.map,&tile.entries,0,0,0);
        let mut checked=0;
        for q in 0..4 {
            let e=TileEntry::decode(tile.entries[q]);let pixels=g.map.tile(e.tile).unwrap();
            for y in 0..8 {for x in 0..8 {
                let ci=pixels[(if e.vflip {7-y}else{y})*8+if e.hflip {7-x}else{x}];
                if ci==0 {continue;}
                let off=(usize::from(e.pal)*16+usize::from(ci))*2;
                let rgb=u16::from_le_bytes([expected[off],expected[off+1]]);
                let expand=|shift:u32|{let v=((rgb>>shift)&31u16) as u8;(v<<3)|(v>>2)};
                let actual=fb.get_pixel((q%2*8+x) as u32,(q/2*8+y) as u32).unwrap();
                assert_eq!([actual.r,actual.g,actual.b],[expand(0),expand(5),expand(10)],"real original BG palette bank {} color {ci}",e.pal);
                checked+=1;
            }}
        }
        assert!(checked>100,"real opaque metatile samples");
    }

    #[test]
    fn forest_shade_weather_wait_matches_original_sixteen_frames() {
        let mut g=game_on("Route2_ViridianForest_SouthEntrance",7,1);
        let event=g.events.warp_at(7,1).unwrap().clone();g.start_fade_warp(&event);
        let mut input=InputState::new();
        for _ in 0..100 {
            g.update(&input);input.begin_frame();
            if g.warp_anim.as_ref().and_then(|w|w.forest).is_some_and(|t|t.phase==2) {break;}
        }
        assert_eq!(g.warp_anim.as_ref().unwrap().forest.unwrap().phase,2);
        assert_eq!(g.fade_level,1.0);
        // Actual original ROM: phase2 starts black, then coefficients 15..1;
        // phase3 starts with coefficient0 exactly sixteen field frames later.
        for n in 1..=16 {
            g.update(&input);input.begin_frame();
            assert_eq!(g.fade_level,(16-n) as f32/16.0,"original shade coefficient frame {n}");
            assert_eq!(g.warp_anim.as_ref().unwrap().forest.unwrap().phase,if n==16 {3} else {2});
        }
    }

    #[test]
    fn forest_preview_phase1_restarts_global_black_fade_without_door_delay() {
        let mut g=game_on("Route2_ViridianForest_SouthEntrance",7,1);
        let event=g.events.warp_at(7,1).unwrap().clone();g.start_fade_warp(&event);
        let mut w=g.warp_anim.take().unwrap();
        for _ in 0..16 {g.advance_warp(&mut w);}
        let WarpKind::DefaultExit {door,phase,wipe_frame,..}=w.kind else {panic!("forest field arrival")};
        // Existing global field fade is deliberately white/delayed. The native
        // forest phase1 calls FadeInFromBlack regardless of that previous fade.
        w.kind=WarpKind::DefaultExit {door,phase,wipe_frame,
            fade:crate::fade::PaletteFade::begin(3,16,0,crate::fade::FadeColor::White,false)};
        g.fade_color=(1.0,1.0,1.0);
        g.advance_warp(&mut w);assert_eq!(w.forest.unwrap().phase,1);
        g.advance_warp(&mut w);assert_eq!(w.forest.unwrap().phase,2);
        assert_eq!(g.fade_color,(0.0,0.0,0.0),"native phase1 replaces the global fade");
        let WarpKind::DefaultExit {fade,..}=w.kind else {unreachable!()};
        assert_eq!(fade.bg_coeff(),16,"the new fade starts from black on this frame");
        g.advance_warp(&mut w);
        assert_eq!(g.fade_level,15.0/16.0,"shade weather ignores the old door delay and palette finishing tail");
        assert!(w.weather_fade.is_some());
        g.warp_anim=Some(w);pump_warp(&mut g);assert!(!g.script_lock);
    }

    #[test]
    fn forest_preview_keeps_arrival_locked_and_does_not_accept_held_b() {
        for visited in [false,true] {
            let mut g=game_on("Route2_ViridianForest_SouthEntrance",7,1);
            if visited {g.flags.set("FLAG_WORLD_MAP_VIRIDIAN_FOREST");}
            let event=g.events.warp_at(7,1).unwrap().clone();
            g.start_fade_warp(&event);let mut w=g.warp_anim.take().unwrap();
            for _ in 0..16 {g.advance_warp(&mut w);}
            let duration=if visited {40} else {120};
            assert_eq!(w.forest.unwrap().duration,duration);
            assert!(matches!(w.kind,WarpKind::DefaultExit {..}));
            assert!(g.native_field_tasks.map_name_popup.is_none(),"forest window replaces the ordinary popup");
            let tile=g.actor.tile();g.warp_anim=Some(w);
            let mut input=InputState::new();input.begin_frame();
            input.press(GbButton::B);input.press(GbButton::Right);
            for _ in 0..100 {
                g.update(&input);input.begin_frame();
                if g.warp_anim.as_ref().unwrap().forest.unwrap().phase==3 {break;}
            }
            assert_eq!(g.warp_anim.as_ref().unwrap().forest.unwrap().phase,3);
            for _ in 0..duration {
                g.update(&input);input.begin_frame();
                assert_eq!(g.warp_anim.as_ref().unwrap().forest.unwrap().phase,3);
                assert_eq!(g.actor.tile(),tile);assert!(g.script_lock);
            }
            g.update(&input);
            assert_eq!(g.warp_anim.as_ref().unwrap().forest.unwrap().phase,4);
            input.release(GbButton::B);input.release(GbButton::Right);pump_warp(&mut g);
            assert_eq!(g.map.name(),"ViridianForest");assert!(!g.script_lock);
        }
    }

    #[test]
    fn default_warp_source_fade_uses_native_headers_and_resets_old_color() {
        for (destination,color) in [
            ("MtMoon_1F",(0.0,0.0,0.0)),
            ("NavelRock_1F",(1.0,1.0,1.0)),
            ("CeladonCity_Condominiums_2F",(0.0,0.0,0.0)),
        ] {
            for door in [false,true] {
                let mut g=game_on("CeladonCity_Condominiums_1F",4,2);
                g.fade_color=if color==(0.0,0.0,0.0) {(1.0,1.0,1.0)}else{(0.0,0.0,0.0)};
                let mut event=g.events.warp_at(4,2).unwrap().clone();
                event.dest_map_name=Some(destination.into());event.dest_warp_id=0;
                g.start_fade_warp(&event);
                let mut w=g.warp_anim.take().unwrap();
                if door {w.kind=WarpKind::Door;w.stage=3;w.frame=0;}
                g.advance_warp(&mut w);
                assert_eq!(g.fade_color,color,"source door={door} into {destination}");
            }
        }
    }

    #[test]
    fn directional_stair_source_fixed_offsets_and_bike_prepare_delay() {
        for (map,x,behavior,face,speed,expected) in [
            ("CeladonCity_Condominiums_1F",4,MB_UP_RIGHT_STAIR_WARP,Direction::Right,(16,-10),[(3,0),(4,-1),(6,-2)]),
            ("CeladonCity_Condominiums_2F",2,MB_UP_LEFT_STAIR_WARP,Direction::Left,(-17,-10),[(-4,0),(-5,-1),(-7,-2)]),
            ("CeladonCity_Condominiums_2F",4,MB_DOWN_RIGHT_STAIR_WARP,Direction::Right,(17,3),[(3,0),(4,0),(6,1)]),
            ("CeladonCity_Condominiums_3F",2,MB_DOWN_LEFT_STAIR_WARP,Direction::Left,(-17,3),[(-4,0),(-5,0),(-7,1)]),
        ] {
            let mut g=game_on(map,x,2);g.set_player_facing(face);
            assert_eq!(g.map.behavior_at(x,2),behavior);
            g.bike_riding=true;g.turn_beat=3;
            let warp=g.events.warp_at(x,2).unwrap().clone();g.start_stair_warp(&warp,behavior);
            assert!(!g.bike_riding);assert!(g.camera_locked);assert!(g.field_controls_locked());
            let mut w=g.warp_anim.take().unwrap();
            for _ in 0..4 {g.advance_warp(&mut w);}
            let WarpKind::Stairs {task}=w.kind else {panic!("stairs")};
            assert_eq!(task.data[15],12,"held preparation must precede bike delay");
            g.turn_beat=0;
            for _ in 0..12 {g.advance_warp(&mut w);assert_eq!(w.stage,1);assert_eq!(w.offset,(0,0));}
            g.advance_warp(&mut w);assert_eq!(w.stage,2);
            assert_eq!(g.teleport_sprite_priority,Some(1));
            let WarpKind::Stairs {task}=w.kind else {panic!("stairs")};
            assert_eq!((task.data[2],task.data[3]),speed);
            for frame in 1..=12 {
                g.advance_warp(&mut w);
                if frame==7 {assert_eq!(w.offset,expected[0]);}
                if frame==8 {assert_eq!(w.offset,expected[1]);}
                if frame==12 {assert_eq!(w.offset,expected[2]);assert_eq!(w.stage,3);}
                assert_eq!(g.actor.tile(),(x,2),"source slide offsets do not move object coordinates");
            }
        }
    }

    #[test]
    fn directional_stair_arrival_recovers_native_offsets_for_sixteen_frames() {
        let registry=MapRegistry::load_all();
        for (behavior,sx,sy,face) in [
            (MB_UP_RIGHT_STAIR_WARP,16i16,-10i16,Direction::Left),
            (MB_DOWN_RIGHT_STAIR_WARP,17,3,Direction::Left),
            (MB_UP_LEFT_STAIR_WARP,-17,-10,Direction::Right),
            (MB_DOWN_LEFT_STAIR_WARP,-17,3,Direction::Right),
        ] {
            let (map,x,y)=registry.names().into_iter().find_map(|name| {
                let map=registry.get(name);
                let events=MapEvents::parse(map.events_json()).ok()?;
                events.warps.iter().find(|w|map.behavior_at(w.x,w.y)==behavior)
                    .map(|w|(name,w.x,w.y))
            }).expect("native warp for each directional staircase");
            eprintln!("stair fixture {map}({x},{y}) behavior={behavior:#x}");
            let mut g=game_on(map,x,y);g.enter_map(map,x,y);
            assert_eq!(g.map.behavior_at(x,y),behavior,"native staircase at {map}");
            assert_eq!(g.actor.facing(),face);
            let mut w=WarpAnim {kind:WarpKind::Fade,stage:0,frame:0,door:(x,y),
                dest:(map.into(),x,y),dest_warp_id:-1,offset:(0,0),forest:None,weather_fade:None};
            g.start_default_warp_exit(&mut w,"MAP_TYPE_INDOOR");
            // Task_ExitStairs case0 initializes signed 1/32-pixel offsets.
            g.advance_warp(&mut w);
            assert_eq!(w.offset,((sx*16)>>5,(sy*16)>>5),"stair initial sprite displacement at {map}");
            assert_eq!(g.held_state(ObjectSlotOwner::Player),Some(HeldMovement::Running));
            assert!(g.script_lock_all);
            for elapsed in 1..=16i16 {
                g.advance_warp(&mut w);
                assert_eq!(w.offset,((sx*(16-elapsed))>>5,(sy*(16-elapsed))>>5),
                    "signed fixed-point offset frame {elapsed} at {map}");
                assert_eq!(g.actor.tile(),(x,y),"sprite offset does not move the object coordinates");
                assert!(g.script_lock_all);
            }
            // Weather/fade owns the release even after the slide has ended.
            for _ in 0..4 {g.advance_warp(&mut w);}
            assert!(g.script_lock_all);
            g.teleport_weather_palette_state=0;
            for _ in 0..80 {if w.stage==5 {break;}g.advance_warp(&mut w);}
            assert_eq!(w.offset,(0,0));assert_eq!(w.stage,5);
            assert!(!g.script_lock_all && !g.camera_locked);
        }
    }

    #[test]
    fn default_warp_exit_game_corner_walks_out_and_returns() {
        let mut g = game_on("CeladonCity_GameCorner", 9, 12);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "CeladonCity");
        assert_eq!(g.actor.tile(), (34, 22), "native Task_ExitDoor walks below the destination warp");
        assert_eq!(g.location_warp_id, 0, "held exit does not change warp identity");
        assert!(g.warp_anim.is_none() && !g.script_lock && !g.script_lock_all);
        assert_eq!(g.held_state(ObjectSlotOwner::Player), None);
        assert!(g.scene_door.is_none());
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "CeladonCity_GameCorner");
        assert_eq!(g.actor.tile(), (9, 13), "south arrow arrival does not walk automatically");
        assert!(!g.script_lock && g.warp_anim.is_none());
    }

    #[test]
    fn default_warp_exit_door_waits_hides_and_uses_held_movement() {
        let mut g = game_on("CeladonCity", 34, 21);
        let mut w = WarpAnim { kind: WarpKind::Fade, stage: 0, frame: 0,
            door: (0, 0), dest: ("CeladonCity".into(), 34, 21), dest_warp_id: 0, offset: (0, 0), forest: None, weather_fade: None };
        g.start_default_warp_exit(&mut w, "MAP_TYPE_INDOOR");
        g.warp_anim = Some(w);
        let slot = g.object_slot_for(ObjectSlotOwner::Player).unwrap();
        let mut input = InputState::new();
        idle_frames(&mut g, 1);
        assert!(g.scene_door.is_none(), "case 5 starts the wipe before counting");
        for frame in 1..=25 {
            input.begin_frame(); input.press(GbButton::Start); g.update(&input);
            assert!(g.menu.is_none() && g.script_lock_all && g.object_invisible[slot]);
            assert_eq!(g.actor.tile(), (34, 21));
            assert_eq!(g.scene_door.is_some(), frame == 25);
        }
        idle_frames(&mut g, SCENE_DOOR_FRAMES);
        assert_eq!(g.held_state(ObjectSlotOwner::Player), Some(HeldMovement::Running));
        assert!(!g.object_invisible[slot]);
        assert!(g.script_lock_all, "held arrival still owns input");
        idle_frames(&mut g, 14);
        assert!(g.scene_door.as_ref().is_some_and(|d| !d.opening));
        idle_frames(&mut g, 100);
        assert_eq!(g.actor.tile(), (34, 22));
        assert!(!g.script_lock_all && g.warp_anim.is_none());
    }

    #[test]
    fn door_warp_anim_sequence() {
        let mut g = game_on("PalletTown", 6, 8);
        // Door tile (6,7) is METATILE_PalletTown_Door — the sheet resolves.
        let metatile = GameMap::block_metatile_id(g.map.block_at(6, 7));
        assert_eq!(metatile, 0x2A3, "METATILE_PalletTown_Door");
        assert!(firered_data::door_anim(metatile).is_some(), "sheet lookup");

        // Hold Up: the stationary frame fires the cutscene (input stays dead
        // through it), then stages run 0..4 exactly like Task_DoorWarp.
        let mut input = InputState::new();
        input.press(GbButton::Up);
        let mut open_log: Vec<Option<usize>> = Vec::new();
        let mut walkin_player: Vec<usize> = Vec::new();
        let mut close_log: Vec<Option<usize>> = Vec::new();
        for _ in 0..110 {
            input.begin_frame();
            g.update(&input);
            let Some(w) = &g.warp_anim else { break };
            if matches!(w.kind, WarpKind::DefaultExit { .. }) { continue; }
            assert!(matches!(w.kind, WarpKind::Door));
            let img = door_anim_frame(Some(w)).map(|(_, _, i)| i);
            match w.stage {
                0 => open_log.push(img),
                1 => walkin_player.push(g.player_frame().0),
                2 => close_log.push(img),
                _ => {}
            }
        }
        assert_eq!(open_log.len(), 16, "door opens over 16 frames");
        assert_eq!(
            open_log,
            [vec![None; 4], vec![Some(0); 4], vec![Some(1); 4], vec![Some(2); 4]].concat(),
            "closed, then three increasingly-open frames"
        );
        // Walk-in: a full [step][still] WALK_NORMAL_UP (up: still=1, legs 5/6),
        // on the leg the rhythm is on. The press that spotted the door was a
        // turn (the spawn faces south), and that beat spent leg A (a fresh map
        // load starts on it: `SetStepAnimHandleAlternation` leaves the face
        // anim's index 0 alone, M998), so the walk-in takes leg B.
        assert_eq!(walkin_player, [vec![6; 8], vec![1; 8]].concat());
        assert_eq!(close_log.len(), 16, "door closes over 16 frames");
        assert_eq!(
            close_log,
            [vec![Some(2); 4], vec![Some(1); 4], vec![Some(0); 4], vec![None; 4]].concat(),
            "three closing frames, then the closed metatile"
        );
        assert_eq!(g.map.name(), "PalletTown_PlayersHouse_1F", "warp lands");
    }

    #[test]
    fn stairs_to_second_floor() {
        // Walking north onto the east-facing stair does not itself warp.
        // The current tile requires eastward held input after facing east.
        let mut g = game_on("PalletTown_PlayersHouse_1F", 4, 8);
        g.story_flags.push("pika_intro_seen".into()); // skip the pika intro
        step(&mut g, GbButton::Right, STEP * 6); // (4,8) -> (10,8)
        assert_eq!(g.actor.tile(), (10, 8));
        step(&mut g, GbButton::Up, STEP * 6);
        assert_eq!(g.actor.tile(),(10,2));
        assert_eq!(g.map.name(),"PalletTown_PlayersHouse_1F");
        step(&mut g,GbButton::Right,STEP);
        assert_eq!(g.map.name(), "PalletTown_PlayersHouse_2F");
    }

    /// Native source task: held preparation, twelve slide updates, then
    /// palette/music completion and the destination's Task_ExitStairs.
    #[test]
    fn stair_warp_cutscene_timeline() {
        let mut g=game_on("CeladonCity_Condominiums_1F",4,2);
        g.set_player_facing(Direction::Right);
        let mut input=InputState::new();input.begin_frame();input.press(GbButton::Right);g.update(&input);
        assert!(g.warp_anim.is_some());input.release(GbButton::Right);
        let mut source_fade=Vec::new();
        let mut stage_log: Vec<(u32, u8)> = Vec::new();
        let mut saw_initial_offset=false;
        let mut saw_fast_animation=false;
        for _ in 0..120 {
            input.begin_frame();input.press(GbButton::Start);
            g.update(&input);
            assert!(g.menu.is_none(),"warp callback owns START input");
            if let Some(w) = &g.warp_anim {
                if matches!(w.kind,WarpKind::Stairs {..}) {
                    stage_log.push((w.frame,w.stage));
                    if w.stage==3 {source_fade.push(g.fade_level);}
                }
                if let WarpKind::DefaultExit {phase:12,..}=w.kind {
                    assert_eq!(g.map.name(),"CeladonCity_Condominiums_2F");
                    assert_eq!(g.actor.tile(),(4,2));
                    if w.frame==0 {assert_eq!(w.offset,(8,1));saw_initial_offset=true;}
                    if w.frame==1 {
                        assert_eq!(g.player_animation.number,10,"fast west walk in place");
                        saw_fast_animation=true;
                    }
                }
            } else {break;}
        }
        assert!(g.warp_anim.is_none(),"native arrival callback finishes");
        assert!(saw_initial_offset && saw_fast_animation);
        assert_eq!(g.map.name(),"CeladonCity_Condominiums_2F");
        assert_eq!(g.actor.tile(),(4,2));assert_eq!(g.actor.facing(),Direction::Left);
        assert!(!g.script_lock_all && !g.camera_locked);
        assert_eq!(g.fade_level,0.0);
        let dur=|st:u8|->u32 {stage_log.iter().filter(|(_,s)|*s==st).count() as u32};
        assert_eq!(dur(2),12,"native Task_StairWarp case2 slide updates");
        assert_eq!(source_fade.first().copied(),Some(0.0));
        assert_eq!(source_fade.last().copied(),Some(1.0));
        assert!(source_fade.iter().any(|&v|v>0.0 && v<1.0));
    }

    #[test]
    fn arrow_mat_does_not_warp_on_wrong_direction() {
        // Standing on the south-arrow mat holding Up (toward the room) must not
        // warp; the real game only fires arrow warps on their own direction.
        let mut g = game_on("PalletTown_PlayersHouse_1F", 4, 8);
        g.story_flags.push("pika_intro_seen".into()); // skip the pika intro
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "PalletTown_PlayersHouse_1F");
        assert_eq!(g.actor.tile(), (4, 7)); // walked up off the mat
    }

    #[test]
    fn warp_landing_is_not_retriggered() {
        // Landing on the indoor mat must NOT warp straight back out (placement
        // is not a step; arrow warp needs its direction held).
        let mut g = game_on("PalletTown", 6, 8);
        g.story_flags.push("pika_intro_seen".into()); // skip the pika intro
        step(&mut g, GbButton::Up, 1);
        pump_warp(&mut g); // door cutscene
        assert_eq!(g.map.name(), "PalletTown_PlayersHouse_1F");
        let mut input = InputState::new();
        for _ in 0..30 {
            input.begin_frame();
            g.update(&input); // idle on the mat
        }
        assert_eq!(g.map.name(), "PalletTown_PlayersHouse_1F");
    }

    #[test]
    fn connections_route1_pallet_viridian() {
        // Route1 bottom edge -> PalletTown (offset 0).
        let mut g = game_on("Route1", 12, 39);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "PalletTown");
        assert_eq!(g.actor.tile(), (12, 0));

        // Pallet top edge -> Route1 (both maps' edges open at x=12..13).
        let mut g = game_on("PalletTown", 12, 0);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "Route1");
        assert_eq!(g.actor.tile(), (12, 39));

        // Route1 top edge -> ViridianCity (offset -12: route x12 -> viridian x24).
        let mut g = game_on("Route1", 12, 0);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "ViridianCity");
        assert_eq!(g.actor.tile(), (24, 39));
    }

    #[test]
    fn unconverted_edges_are_walled() {
        // Pallet bottom edge (Route21_North not converted): blocked in place.
        let mut g = game_on("PalletTown", 5, 19);
        step(&mut g, GbButton::Down, 24);
        assert_eq!(g.map.name(), "PalletTown");
        assert_eq!(g.actor.tile(), (5, 19));
    }

    /// Answer a level-up learn prompt (`PSS_MODE_SELECT_MOVE`) the way a
    /// player would — B backs out, so the move is not learned — since a
    /// scripted walk cannot run while the summary is up.
    fn dismiss_learn_prompt(g: &mut FireRedGame) {
        while g
            .menu
            .as_ref()
            .map(|m| m.move_select.is_some())
            .unwrap_or(false)
        {
            press(g, GbButton::B);
        }
    }

    /// Run the field frames until every level-up evolution a battle banked has
    /// played out (M822): the scene owns the frame while it is up, and the
    /// field (scripts, walking, warps) only moves afterwards —
    /// `WaitForEvoSceneToFinish`, src/battle_main.c:3904-3909. No buttons: the
    /// scene runs its own length out (the ROM's cycle, which A does not skip —
    /// only B stops it), and pressing A on the frame it confirms would land on
    /// the learn prompt the scene itself then opens. A level-up learn prompt
    /// in the way of the *next* scene is backed out first (B), since the ROM
    /// settles it before the scene starts. The scene's own closing page
    /// (`EVOSTATE_SET_MON_EVOLVED`) is ticked through with no buttons as well
    /// — its own press-wait runs out — so that the press a test makes next
    /// lands on the learn prompt the scene opened, not on the page in front of
    /// it.
    fn drain_evolutions(g: &mut FireRedGame) {
        let idle = InputState::new();
        for _ in 0..8000 {
            if g.evolution_scene.is_none() && g.pending_evolutions.is_empty()
                && g.battle_evolution_return.is_none() {
                return;
            }
            if g.evolution_scene.as_ref().is_some_and(|s|s.phase==EVO_LEARN_MOVES)
                && !g.pending_learns.is_empty() {drive_evolution_learn_frame(g,false);continue;}
            // The scene's closing page (`EVOSTATE_SET_MON_EVOLVED`): it waits
            // for a press, which the drive answers so the scene is off the
            // screen before the caller's next action. New-form learning
            // follows this page and keeps the evolution callback alive.
            if g.evolution_scene.as_ref().is_some_and(|s|s.phase==EVO_CANCEL_TEXT && s.typed>=s.total_frames()) {
                press(g,GbButton::A);continue;
            }
            if let Some(scene) = g.evolution_scene.as_ref() {
                if scene.phase == EVO_SET_MON_EVOLVED {
                    g.sfx.frame_tick();
                    if scene.congrats_waiting() {
                        init_keys();
                        let mut page_input = InputState::new();
                        page_input.begin_frame();
                        page_input.press(GbButton::A);
                        read_keys(&page_input);
                        g.tick_evolution(&page_input);
                    } else {
                        g.tick_evolution(&idle);
                    }
                    continue;
                }
            }
            // The direct tick below bypasses `update`'s `sfx.frame_tick`.
            g.sfx.frame_tick();
            // Drain both battle asks and the still-owned scene's asks;
            // callers inspecting a particular ask use the summary driver.
            if g.menu
                    .as_ref()
                    .map(|m| m.move_select.is_some())
                    .unwrap_or(false)
            {
                dismiss_learn_prompt(g);
                continue;
            }
            let mut input = InputState::new();
            input.begin_frame();
            g.update(&input);
        }
        panic!("the level-up evolutions never finished");
    }

    fn drive_evolution_learn_frame(g:&mut FireRedGame,accept:bool) {
        let s=g.evolution_scene.as_ref().unwrap();
        let ready=s.typed>=s.total_frames();
        let button=match s.learn_stage {
            EvolutionLearnStage::Intro1|EvolutionLearnStage::Intro2|EvolutionLearnStage::Skipped if ready=>Some(GbButton::A),
            EvolutionLearnStage::HmWarning|EvolutionLearnStage::Poof|EvolutionLearnStage::Forgot|EvolutionLearnStage::And|EvolutionLearnStage::Learned
                if ready && g.sfx.se_busy_until().is_none()=>Some(GbButton::A),
            EvolutionLearnStage::DeleteChoice=>Some(if accept {GbButton::A} else {GbButton::B}),
            EvolutionLearnStage::StopChoice=>Some(GbButton::A),
            EvolutionLearnStage::Summary if !accept=>Some(GbButton::B),
            _=>None,
        };
        if let Some(b)=button {press(g,b);} else {idle_frames(g,1);}
    }

    fn drive_evolution_to_move_summary(g:&mut FireRedGame) {
        for _ in 0..8000 {
            if g.evolution_scene.as_ref().is_some_and(|s|s.phase==EVO_LEARN_MOVES && s.learn_stage==EvolutionLearnStage::Summary)
                && g.menu.is_some() {idle_frames(g,1);return;}
            if g.evolution_scene.as_ref().is_some_and(|s|s.phase==EVO_LEARN_MOVES) {
                drive_evolution_learn_frame(g,true);
            } else if g.evolution_scene.as_ref().is_some_and(|s|s.phase==EVO_SET_MON_EVOLVED && s.congrats_waiting()) {
                press(g,GbButton::A);
            } else {idle_frames(g,1);}
        }
        panic!("evolution's move summary did not open");
    }

    /// The field after a battle, ready to walk: the banked evolutions play out
    /// (M822), any box the post-battle script opened is paged away and a
    /// level-up / evolution learn prompt is backed out — the scene now sits
    /// between the battle and the script, so a test that walks straight
    /// afterwards has to let all of it through.
    fn settle_field(g: &mut FireRedGame) {
        for _ in 0..6000 {
            if g.evolution_scene.as_ref().is_some_and(|s|s.phase==EVO_LEARN_MOVES)
                && !g.pending_learns.is_empty() {drive_evolution_learn_frame(g,false);continue;}
            if g.evolution_scene.is_none()
                && g.pending_evolutions.is_empty()
                && g.battle_evolution_return.is_none()
                && g.dialogue.is_none()
                && g.script_run.is_none()
                && g.menu.is_none()
            {
                return;
            }
            if g.menu.is_some() {
                // A learn prompt (the battle's or the scene's own, M823): a
                // player backs it out with B and walks on.
                press(g, GbButton::B);
            } else {
                scene_text_step(g);
            }
        }
        panic!("the field never came back: script={:?}, dialogue={:?}", g.script_run.as_ref().map(|r| (&r.label, &r.frames, &r.wait)), g.dialogue.as_ref().map(|d| (d.text(), d.revealed, d.page_len, d.page, d.pages.len(), d.box_age, d.turn_wait, d.choice.clone())));
    }

    /// Move the start menu cursor onto `item` (FRLG order, `sStartMenuOrder`)
    /// with real presses — the tests name the row instead of counting downs, so
    /// a reorder can't silently retarget them.
    fn menu_cursor_to(g: &mut FireRedGame, item: &str) {
        let idx = g.menu.as_ref().expect("start menu open").root_items()
            .iter()
            .position(|i| *i == item)
            .unwrap_or_else(|| panic!("start menu has no {item} row"));
        let idx = crate::studio_ui::start_menu().map_or(idx, |s| s.entries()
            .position(|e| e.action_index() == idx)
            .unwrap_or_else(|| panic!("start menu hides {item}")));
        // The native start menu wraps at either end. Follow the observed
        // cursor with real presses so its previous row and the menu's opening
        // tasks cannot silently shift the requested action.
        for _ in 0..crate::battle::StartMenu::ROOT_ITEMS.len() * 2 {
            if g.menu.as_ref().expect("start menu remains open").cursor == idx { break; }
            press(g, GbButton::Down);
        }
        assert_eq!(g.menu.as_ref().unwrap().cursor, idx);
    }

    /// The NPCs actually on the field. Since M568 every template becomes an
    /// `Npc`, but one whose flag is up sits off it (`hidden`) until a scene's
    /// `addobject` brings it out — so "is this object here?" means
    /// `on_field(g).any(...)`, not `on_field(&g).any(...)`.
    fn on_field<'a>(g: &'a FireRedGame) -> impl Iterator<Item = &'a Npc> {
        g.npcs.iter().filter(|n| !n.hidden)
    }

    /// Run `n` frames with nothing held (the slot machine's own clock, M525).
    fn idle_frames(g: &mut FireRedGame, n: u32) {
        let mut input = InputState::new();
        for _ in 0..n {
            input.begin_frame();
            g.update(&input);
        }
    }

    fn wait_hall_of_fame_save(game: &mut FireRedGame, count: usize) {
        for _ in 0..1000 {
            if game.hof_test_saves.len() >= count { return; }
            idle_frames(game, 1);
        }
        panic!("Hall of Fame did not reach its forced-save callback");
    }

    /// 走完开场那两条过场链（M901 的皮卡丘离场、M902 的操作说明离场）：那些帧
    /// **一个输入都不看**，落在里面的按键只会被吞掉 —— 泵出来让调用者的下一按
    /// 落在能看见它的那一帧（与 `pump_warp`/`pump_menu` 一个道理）。
    fn pump_intro(g: &mut FireRedGame) {
        let mut input = InputState::new();
        for _ in 0..400 {
            let chained = g
                .intro
                .as_ref()
                .map(|i| {
                    i.exit.is_some() || i.guide_exit.is_some() || i.guide_flip.is_some()
                })
                .unwrap_or(false);
            if !chained {
                return;
            }
            input.begin_frame();
            g.update(&input);
        }
        panic!("intro chain did not finish");
    }

    fn settle_script_opening(g: &mut FireRedGame) {
        // High-level interaction helpers wait for the initial lock and its
        // following bytecode callback. Exact frame tests use update directly.
        for _ in 0..256 {
            if g.script_debugger.paused { return; }
            if g.script_run.as_ref().is_some_and(|r| matches!(r.wait,ScriptWait::Freeze {..})) {
                idle_frames(g,1);
                continue;
            }
            if g.script_run.as_ref().is_some_and(|r|
                r.engine==ScriptEngine::Legacy && r.wait==ScriptWait::None && r.delay==0)
            {
                // Script setup and native predicate completion both leave
                // bytecode for the next callback. Wait without acknowledging
                // a message or advancing an owned battle/menu.
                idle_frames(g,1);
                continue;
            }
            return;
        }
        panic!("initial native freeze callback did not finish");
    }

    fn press(g: &mut FireRedGame, b: GbButton) {
        // One synthetic frame with the button down and no release: a *fresh
        // edge*, so the key-repeat state (`ReadKeys`) must not think the
        // button was already held a frame ago — a real hand always lets go.
        init_keys();
        let mut input = InputState::new();
        input.begin_frame();
        input.press(b);
        g.update(&input);
        // Like menu/warp settling below, let the native lock callback finish
        // before a test issues the next distinct interaction press. Raw frame
        // tests use update directly and retain exact timing assertions.
        settle_script_opening(g);
        pump_warp(g); // a door press runs its cutscene to arrival (M268)
        pump_menu(g); // a menu open waits out the progressive draw (M269)
        pump_menu_entry(g); // a page's own load + fade-in (M650/M651)
        pump_menu(g); // return callback redraw + field fade before input
        for _ in 0..2 {
            if !g.menu.as_ref().is_some_and(|m|m.summary_move_refresh>0) {break;}
            idle_frames(g,1);
        }
        pump_summary_tasks(g);
        for _ in 0..200 {
            if !g.evolution_scene.as_ref().is_some_and(|e|matches!(e.learn_stage,
                EvolutionLearnStage::SummaryExitStart|EvolutionLearnStage::SummaryExitFade|
                EvolutionLearnStage::SummaryReturnLoad|EvolutionLearnStage::SummaryReturnFade)) {break;}
            idle_frames(g,1);
        }

        pump_encounter(g); // an encounter press waits out the blink (M270)
        pump_sight(g); // a sight press waits out the "!" + walk (M273)
        pump_trainer_intro(g); // a trainer battle's own opening (M728)
        pump_intro(g); // an intro hand-off chain takes no input at all (M901/M902)
    }

    /// High-level interactions wait for the native callback ladder. Raw
    /// frame tests call update directly and retain their exact boundaries.
    /// Leave HM state5 pending so its next-callback print can be inspected.
    fn pump_summary_tasks(g: &mut FireRedGame) {
        use crate::summary_selection::Phase;
        for _ in 0..1000 {
            let busy = g.menu.as_ref().is_some_and(|m|
                m.field_summary_flow.is_some() || m.summary_flip.is_some()
                || m.summary_details_transition.is_some()
                || m.summary_selection_setup.is_some()
                || m.summary_selection_return.is_some()
                || m.summary_selection_task.as_ref().is_some_and(|task|
                    matches!(task.phase, Phase::FadeInStart | Phase::FadeInWait
                        | Phase::Buffer | Phase::Upload | Phase::AnswerLatch | Phase::FadeOutWait)));
            if !busy { return; }
            idle_frames(g, 1);
        }
        panic!("SUMMARY task callbacks did not finish");
    }

    /// Walk the START menu to BAG and open it, waiting out the screen's whole
    /// entry: the START menu's own fade-out (`StartMenu_FadeScreenIfLeavingOverworld`
    /// → `FadeScreen(FADE_TO_BLACK, 0)`, src/start_menu.c:444-455), the bag's
    /// `LoadBagMenuGraphics` black hold and its fade-up from black
    /// (`BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, RGB_BLACK)`,
    /// src/item_menu.c:924) — input is dead until it lands (M651).
    fn open_bag(g: &mut FireRedGame) {
        press(g, GbButton::Start);
        menu_cursor_to(g, "BAG");
        press(g, GbButton::A);
        pump_menu_entry(g);
        idle_frames(g, 20);
    }

    /// Walk the START menu to OPTION and open it, waiting out the screen's
    /// own entry fade (`BeginNormalPaletteFade(PALETTES_ALL, 0, 0x10, 0,
    /// RGB_BLACK)`, src/option_menu.c:369) — input is dead until it lands.
    fn open_option_menu(g: &mut FireRedGame) {
        press(g, GbButton::Start);
        menu_cursor_to(g, "OPTION");
        press(g, GbButton::A);
        idle_frames(g, 20);
    }

    /// Drive one Trainer Tower function through the real dispatch: a
    /// `ttower_*` macro is a `setvar VAR_0x8004` plus the `special`, so this
    /// is exactly what the tower's scripts do (M579).
    fn tower_call(g: &mut FireRedGame, func: u16) {
        g.vars.set("VAR_0x8004", func);
        let mut run = ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: "TrainerTower_EventScript_Owner".to_string(),
            owner: None,
            frames: vec![("TrainerTower_EventScript_Owner".to_string(), 0)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        };
        let _ = g.call_trainer_tower_func(&mut run);
    }

    /// Test helper: weaken and auto-win the active battle, if any
    /// (room-entry sight battles in ladder/flow tests).
    fn win_current_battle(g: &mut FireRedGame) {
        if g.battle.is_some() {
            if let Some(b) = g.battle.as_mut() {
                b.debug_weaken_enemies(1);
                b.player.level = 70;
                b.player.max_hp = 300;
                b.player.hp = 300;
                b.player.attack = 300;
                b.player.sp_atk = 300;
                b.player.speed = 300;
            }
            run_battle_to_completion(g);
        }
        // A win that leveled a mon into an evolution owes its scene — and the
        // post-battle script its own box — before the field is anybody's again
        // (M822).
        settle_field(g);
    }

    #[test]
    fn npc_dialogue_opens_and_types() {
        // Rival's house: Daisy at (10,6). Stand left of her facing right, press A.
        let mut g = game_on("PalletTown_RivalsHouse", 9, 6);
        press(&mut g, GbButton::Right); // face her (blocked by NPC, no step)
        assert_eq!(g.actor.facing(), dotzuki_engine::overworld::types::Direction::Right);
        press(&mut g, GbButton::A);
        assert!(field082_registered_text(&g).is_some(), "dialogue should open");
        field082_read_text(&mut g, "Daisy's original message publication");
        idle_frames(&mut g, 5);
        let printer = g.native_field_message.debug()["printer"].clone();
        let offset = printer["offset"].as_u64().unwrap();
        assert!(offset > 0 && offset < printer["raw"].as_array().unwrap().len() as u64,
            "the native printer has only revealed part of the message: {printer}");
        assert_eq!(printer["active"], true);
        // Original text.c accelerates held A after a fresh edge during a
        // glyph delay. It does not finish a whole page on one press.
        field029_wait_until(&mut g, "Daisy glyph delay", |g|
            g.native_field_message.debug()["printer"]["delay"].as_u64().unwrap_or(0) > 0);
        field029_tap(&mut g, GbButton::A);
        assert_eq!(g.native_field_message.debug()["printer"]["sped_up"], true);
        field082_finish(&mut g, "Daisy releases the field after acknowledgement");
    }

    #[test]
    fn npc_turns_to_face_player() {
        let mut g = game_on("PalletTown_RivalsHouse", 9, 6);
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::A);
        let daisy = g.npcs.iter().find(|n| n.tile() == (10, 6)).unwrap();
        assert_eq!(daisy.facing, dotzuki_engine::overworld::types::Direction::Left);
    }

    #[test]
    fn npc_blocks_movement() {
        // Walking into Daisy's tile must not move the player.
        let mut g = game_on("PalletTown_RivalsHouse", 9, 6);
        // Short bump: a long hold gives the wandering NPC time to step
        // aside (her movement cadence is unchanged).
        step(&mut g, GbButton::Right, 2);
        assert_eq!(g.actor.tile(), (9, 6));
    }

    #[test]
    fn grass_encounter_fires_deterministically() {
        // Route1 (10,6)..(17,6) is a walkable grass band. Walk back and forth
        // with a fixed seed; an encounter must fire and open a battle.
        let mut g = game_on("Route1", 10, 6);
        for sweep in 0..40 {
            let dir = if sweep % 2 == 0 { GbButton::Right } else { GbButton::Left };
            step(&mut g, dir, STEP * 7);
            if g.pending_encounter.is_some() || g.battle.is_some() {
                break;
            }
        }
        let (species, level) = g
            .pending_encounter
            .clone()
            .or_else(|| g.battle.as_ref().map(|b| (b.enemy.species.clone(), b.enemy.level)))
            .expect("encounter fires in grass");
        assert!(matches!(species.as_str(), "PIDGEY" | "RATTATA"));
        assert!((2..=5).contains(&level));

        // The wild mon builds against the imported pokedex.
        let mon = Mon::new(&g.pokedex, &species, level, &["TACKLE"]);
        assert!(mon.max_hp > 0);
    }

    /// A cave's wild encounter opens with the ROM's own clockwise black wipe
    /// (M727): `GetWildBattleTransition` on a `MAP_TYPE_UNDERGROUND` map is
    /// `TRANSITION_TYPE_CAVE`, whose first column is
    /// `B_TRANSITION_CLOCKWISE_WIPE` (src/battle_setup.c:90) — 37 sweeps of
    /// `Task_ClockwiseWipe` and then `ClockwiseWipe_End`'s `FadeScreenBlack`
    /// (src/battle_transition.c:1207-1405).
    #[test]
    fn cave_encounter_intro_plays_the_clockwise_wipe() {
        let mut g = game_on("MtMoon_1F", 5, 5);
        // A L3 ZUBAT against the L5 starter: `3 < 5` takes the row's first
        // body, the wipe (a level at or above the party's sum would be the
        // GRID_SQUARES body, still the port's old blink).
        g.pending_encounter = Some(("ZUBAT".to_string(), 3));
        let mut phases = Vec::new();
        let mut frames = 0;
        let mut input = InputState::new();
        for _ in 0..150 {
            input.begin_frame();
            g.update(&input);
            frames += 1;
            if let Some(intro) = &g.encounter_intro {
                assert_eq!(intro.transition.id(), 0x0F, "the cave row's wipe");
                if intro.frame > INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES {
                    phases.push(intro.wipe.as_ref().expect("wipe state").phase());
                }
            }
            if g.battle.is_some() {
                break;
            }
        }
        // `Task_Intro`'s own two gray blinks come first (32 frames, shared by
        // every transition), then the sweeps run 4 / 10 / 8 / 10 / 5 frames
        // and `ClockwiseWipe_End` is the 38th; the intro is gone by the frame
        // that builds the battle, so 37 body frames are recorded, the last of
        // them already in `End`.
        assert_eq!(phases.len(), 37, "the wipe's own 37 sweep frames");
        assert_eq!(
            frames,
            70 + INTRO_HANDOVER_FRAMES as usize,
            "32 blink frames, the chain's hand-over and 38 wipe frames"
        );
        let mut counts = [0usize; 7];
        for &p in &phases {
            counts[p as usize] += 1;
        }
        assert_eq!(counts, [0, 3, 10, 8, 10, 5, 1]);
        assert!(g.encounter_intro.is_none(), "the fade hands over to the battle");
        assert!(g.battle.is_some(), "the battle builds behind the fade");
        assert_eq!(g.battle.as_ref().unwrap().enemy.species, "ZUBAT");
    }

    /// The wipe's own post-pass (M727): the window's rows go black from the
    /// centre outward, and the rows the sweep has not reached keep the field.
    #[test]
    fn the_clockwise_wipe_draws_its_windows() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut w = firered_data::battle_transition::ClockwiseWipeState::new();
        w.step(); // The first sweep: rows 1..=80, one pixel at the middle line.
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(255, 0, 0),
        );
        clockwise_wipe(&mut fb, &w);
        let px = |fb: &FrameBuffer, x: usize, y: usize| {
            let o = (y * SCREEN_W as usize + x) * 4;
            [fb.data[o], fb.data[o + 1], fb.data[o + 2]]
        };
        assert_eq!(px(&fb, 120, 40), [0, 0, 0], "the centre line is black");
        assert_eq!(px(&fb, 121, 40), [255, 0, 0], "the window stops at X2");
        assert_eq!(px(&fb, 120, 0), [255, 0, 0], "row 0 is not painted yet");
        assert_eq!(px(&fb, 120, 159), [255, 0, 0], "…and neither is the floor");
        // The last sweep has blacked every row by the time the fade runs.
        for _ in 0..36 {
            w.step();
        }
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(255, 0, 0),
        );
        clockwise_wipe(&mut fb, &w);
        assert_eq!(px(&fb, 0, 0), [0, 0, 0], "the top row is black");
        assert_eq!(px(&fb, 239, 159), [0, 0, 0], "the floor is black");
    }

    /// Repel (decomp FieldUseFunc_Repel + IsWildLevelAllowedByRepel): using
    /// REPEL consumes it and sets a step counter; while active, wild levels
    /// BELOW the lead's level are blocked (equal+ still appear); steps tick
    /// down every completed step.
    #[test]
    fn repel_blocks_lower_level_encounters() {
        let mut g = game_on("Route1", 10, 6);
        // Lead Lv10: Route1 wilds (2-5) are all below -> repel blocks all.
        g.party[0] = firered_data::Mon::new(&g.pokedex, "CHARMANDER", 10, &["SCRATCH"]);
        g.bag.add("MAX_REPEL", 1);
        let idx = g.bag.slots.iter().position(|(n, _)| n == "MAX_REPEL").unwrap();
        let msg = g.use_bag_item_on_lead(idx);
        assert!(msg.contains("MAX_REPEL"), "{}", msg);
        assert_eq!(g.repel_steps, 250, "250 steps set");
        assert!(g.bag.count("MAX_REPEL") == 0, "repel consumed");
        // Walking the grass band with repel: no encounter for many steps.
        for sweep in 0..20 {
            let dir = if sweep % 2 == 0 { GbButton::Right } else { GbButton::Left };
            step(&mut g, dir, STEP * 7);
            if g.pending_encounter.is_some() {
                panic!("repel blocked a low-level encounter");
            }
        }
        assert!(g.repel_steps < 250, "steps ticked down");
        // Using another repel while active is refused (decomp "lingered").
        g.bag.add("REPEL", 1);
        let idx = g.bag.slots.iter().position(|(n, _)| n == "REPEL").unwrap();
        let msg = g.use_bag_item_on_lead(idx);
        assert!(msg.contains("lingered"), "{}", msg);
        assert!(g.bag.count("REPEL") == 1, "second repel kept");
        // Save/load keeps the counter.
        let save = g.to_save();
        assert!(save.repel_steps > 0);
        let mut g2 = FireRedGame::new("Route1").unwrap();
        g2.load_save(&save);
        assert!(g2.repel_steps > 0, "counter survives save/load");
    }

    /// Every mon the engine's own flows make carries the bookkeeping
    /// `CreateBoxMon` writes (pokemon.c:1770): the OT word/name from the save,
    /// the met place from the map it was made on, and the met level.
    #[test]
    fn mons_made_by_the_engine_carry_their_origin() {
        let mut g = FireRedGame::new("PalletTown_PlayersHouse_2F").unwrap();
        g.player_name = "RED".into();
        g.trainer_id = 0x1234_5678;
        let mut gifted = firered_data::Mon::new(&g.pokedex, "CHARMANDER", 5, &["SCRATCH"]);
        g.roll_gift_personality(&mut gifted);
        assert_eq!(gifted.ot_name, "RED");
        assert_eq!(gifted.ot_id, 0x1234_5678);
        assert_eq!(gifted.ot_female,Some(false),"CreateBoxMon records the player's OT gender");
        assert_eq!(gifted.met_place, "PALLET TOWN", "the house's own section");
        assert_eq!(gifted.met_level, 5);

        // A mon caught on the road records where it was caught, and a mon the
        // debug channel hands out follows the same rules unless it overrides
        // them (the visual oracle pins the ROM's own values).
        g.debug_warp_to("ViridianCity", 20, 20).unwrap();
        let mut caught = firered_data::Mon::new(&g.pokedex, "PIDGEY", 4, &["TACKLE"]);
        g.stamp_mon_origin(&mut caught);
        assert_eq!(caught.met_place, "VIRIDIAN CITY");

        let meta = firered_data::pokedex::MonMeta {
            egg: false,
            egg_cycles_left: None,
            ot_name: Some("AAAAAAA".into()),
            met_place: Some("PALLET TOWN".into()),
            met_level: Some(5),
            ot_id: Some(11291),
            exp: None,
            hp: None,
            status: Some(firered_data::battle::StatusCondition::Sleep(4)),
            friendship: Some(91),
            held_item: Some("ORAN_BERRY".into()),
            ..Default::default()
        };
        let ivs = Some(vec![22, 13, 14, 20, 6, 22]);
        g.debug_give_pokemon("CHARMANDER", 6, None, ivs, meta)
            .expect("handed out");
        let given = g.party.last().expect("the new mon");
        assert_eq!(given.held_item.as_deref(), Some("ORAN_BERRY"));
        assert_eq!(given.ot_name, "AAAAAAA", "the harness's own values win");
        assert_eq!(given.ot_id, 11291);
        assert_eq!(given.met_place, "PALLET TOWN");
        assert_eq!(given.status, Some(firered_data::battle::StatusCondition::Sleep(4)));
        assert_eq!(given.friendship, 91);

        // Explicit OT/met/exp metadata must also apply when `ivs` is omitted.
        let meta_no_ivs = firered_data::pokedex::MonMeta {
            egg: false,
            egg_cycles_left: None,
            ot_name: Some("ELYSSA".into()),
            met_place: Some("VERMILION CITY".into()),
            met_level: Some(20),
            ot_id: Some(12345),
            exp: Some(9000),
            hp: None,
            status: None,
            friendship: None,
            held_item: None,
            ..Default::default()
        };
        g.debug_give_pokemon("FARFETCHD", 20, None, None, meta_no_ivs)
            .expect("handed out without explicit IVs");
        let traded = g.party.last().expect("the new traded mon");
        assert_eq!(traded.ot_name, "ELYSSA");
        assert_eq!(traded.ot_id, 12345);
        assert_eq!(traded.met_place, "VERMILION CITY");
        assert_eq!(traded.met_level, 20);
        assert_eq!(traded.exp, 9000);
    }

    #[test]
    fn new_origin_records_both_player_ot_genders_but_continue_preserves_unknown_and_foreign_records() {
        for female in [false,true] {
            let mut g=game_on("Route1",10,6);
            g.player_female=female;g.player_name=if female {"LEAF"}else{"RED"}.into();
            g.trainer_id=0x12345678;
            let mut mon=Mon::new(&g.pokedex,"RATTATA",10,&["TACKLE"]);
            let pokemon_gender=mon.female;
            g.stamp_mon_origin(&mut mon);
            assert_eq!(mon.ot_female,Some(female));
            assert_eq!(mon.ot_id,0x12345678);assert_eq!(mon.ot_name,g.player_name);
            assert_eq!(mon.female,pokemon_gender,"OT gender is independent of Pokemon gender");
            mon.ot_female=None; // an old record did not retain this field
            let mut foreign=mon.clone();foreign.ot_id^=1;foreign.ot_name="OTHER".into();
            foreign.ot_female=Some(!female);foreign.traded=true;
            g.party=vec![mon,foreign];
            let before=g.to_save();g.load_save(&before);
            assert_eq!(g.party[0].ot_female,None,"Continue never guesses historical OT gender");
            assert_eq!(g.party,before.party,"foreign identity and explicit opposite gender survive");
        }
    }

    #[test]
    fn indoor_origin_hatch_and_friendship_use_the_native_map_section() {
        let mut g = game_on("SilphCo_7F", 1, 7);
        let mut mon = g.party[0].clone();
        g.stamp_mon_origin(&mut mon);
        assert_eq!(mon.met_place, "SILPH CO.");
        assert_eq!(mon.met_location, firered_data::quest_log::native_map_section("SilphCo_7F").map(|id| id as u8));
        assert_eq!(place_of("SilphCo_7F"), "SILPH CO.");
        mon.friendship = 100;
        mon.held_item = None;
        g.party[0] = mon;
        g.adjust_friendship(0, FriendshipEvent::Massage);
        assert_eq!(g.party[0].friendship, 104, "native +3 massage and +1 met-section bonus");
        g.run_giveegg("SPECIES_TOGEPI");
        assert_eq!(g.party[1].met_location, Some(firered_data::summary_egg::SPECIAL_EGG));
        assert_eq!(firered_data::summary_egg::for_mon(&g.party[1],g.trainer_id,&g.player_name),firered_data::summary_egg::EggOrigin::TravelingMan);
        g.party[1].egg_steps = 0;
        g.daycare_breeding.step_counter = 254;
        g.daycare_step_tick();
        hatch_until_animation(&mut g);
        assert!(!g.party[1].is_egg);
        assert_eq!(g.party[1].met_level, 0);
        assert_eq!(g.party[1].met_place, "SILPH CO.");
        assert_eq!(g.party[1].met_location, firered_data::quest_log::native_map_section("SilphCo_7F").map(|id| id as u8));
    }

    /// M1013：debug 面 `give_pokemon` 省掉 `moves` 时的那条路径也走
    /// `GiveBoxMonInitialMoveset`（src/pokemon.c:2265）—— 以前是学招表的尾四条。
    /// 三个真机量到的样本直接断言（KAKUNA L9 / RATICATE L27 见
    /// docs/regression-m1011 §1.2，EEVEE L25 见 docs/regression-m1013 §1），
    /// 外加拿手那条不变：调用者给了 `moves` 就用调用者的。
    #[test]
    fn debug_give_pokemon_uses_the_initial_moveset() {
        let mut g = game_on("PalletTown", 8, 9);
        for (species, level, want) in [
            ("KAKUNA", 9u8, &["HARDEN"][..]),
            (
                "EEVEE",
                25,
                &["HELPING_HAND", "SAND_ATTACK", "GROWL", "QUICK_ATTACK"][..],
            ),
            (
                "RATICATE",
                27,
                &["TAIL_WHIP", "QUICK_ATTACK", "HYPER_FANG", "SCARY_FACE"][..],
            ),
        ] {
            g.debug_give_pokemon(species, level, None, None, Default::default())
                .expect("handed out");
            let mon = g.party.last().unwrap();
            assert_eq!(
                mon.moves.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(),
                want,
                "{species} L{level}"
            );
        }
        g.debug_give_pokemon(
            "KAKUNA",
            9,
            Some(vec!["TACKLE".to_string()]),
            None,
            Default::default(),
        )
        .expect("handed out");
        assert_eq!(
            g.party.last().unwrap().moves.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(),
            ["TACKLE"],
            "an explicit list is still the harness's own"
        );
    }

    #[test]
    fn same_seed_same_encounter_sequence() {
        // Determinism: two games with equal seeds produce equal outcomes.
        let run = |seed: u32| -> Vec<Option<(String, u8)>> {
            let mut g = FireRedGame::new("Route1").unwrap();
            g.rng = EncounterRng::new(seed);
            let mut out = Vec::new();
            for sweep in 0..6 {
                let dir = if sweep % 2 == 0 { GbButton::Right } else { GbButton::Left };
                step(&mut g, dir, STEP * 7);
                out.push(g.pending_encounter.take());
            }
            out
        };
        assert_eq!(run(99), run(99));
    }

    #[test]
    fn no_encounters_off_grass() {
        // Pallet Town has no encounter table; walking its paths never fires.
        let mut g = game_on("PalletTown", 8, 9);
        for _ in 0..20 {
            step(&mut g, GbButton::Right, STEP);
            step(&mut g, GbButton::Left, STEP);
        }
        assert!(g.pending_encounter.is_none());
        assert!(g.battle.is_none());
    }

    /// Walk grass until a battle opens, then mash A (FIGHT + advance) until it
    /// M452: the field party menu's action rows are the ROM's own
    /// (`SetPartyMonFieldSelectionActions`): SUMMARY; the mon's field moves
    /// in move-slot order; SWITCH once the party has a second member; MAIL
    /// when the mon holds mail, else ITEM; and CANCEL.
    #[test]
    fn field_party_actions_follow_the_rom_list() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("PalletTown", 8, 9);
        g.party.clear(); // the page under test carries this mon alone
        let mon = Mon::new(&g.pokedex, "CHARMANDER", 6, &["SCRATCH", "CUT", "EMBER", "FLY"]);
        g.party.push(mon);
        press(&mut g, GbButton::Start);
        menu_cursor_to(&mut g, "POKéMON");
        press(&mut g, GbButton::A);
        pump_menu_entry(&mut g); // the page's own load + fade-in (M650)
        press(&mut g, GbButton::A); // open the mon's action window
        let menu = g.menu.as_ref().expect("the start menu is open");
        assert!(matches!(menu.state, crate::battle::MenuState::MonMenu));
        let party: Vec<&firered_data::pokedex::Mon> = g.party.iter().collect();
        let labels: Vec<String> = menu
            .field_party_actions(&party)
            .into_iter()
            .map(|(label, _)| label)
            .collect();
        assert_eq!(
            labels,
            vec!["SUMMARY", "CUT", "FLY", "ITEM", "CANCEL"],
            "a lone mon gets no SWITCH row, its field moves ride in slot order"
        );
        // A second member brings SWITCH in, in front of ITEM.
        let pidgey = Mon::new(&g.pokedex, "PIDGEY", 5, &["TACKLE"]);
        g.party.push(pidgey);
        let rows = |g: &FireRedGame| {
            let party: Vec<&firered_data::pokedex::Mon> = g.party.iter().collect();
            g.menu
                .as_ref()
                .unwrap()
                .field_party_actions(&party)
                .into_iter()
                .map(|(label, _)| label)
                .collect::<Vec<String>>()
        };
        assert_eq!(
            rows(&g),
            vec!["SUMMARY", "CUT", "FLY", "SWITCH", "ITEM", "CANCEL"]
        );
        // Mail swaps ITEM for MAIL (`ItemIsMail`).
        g.party[0].held_item = Some("ORANGE_MAIL".into());
        let labels = rows(&g);
        assert_eq!(labels.last().unwrap(), "CANCEL");
        assert!(labels.contains(&"MAIL".to_string()), "mail rows ({labels:?})");
        // The window draws the rows the ROM's frame shows: the cursor's ▶ at
        // its (1, 4) and the labels at (8, 2), sixteen pixels apart, in the
        // menu's dark grey.
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        let at = |x: usize, y: usize| {
            let o = (y * SCREEN_W as usize + x) * 4;
            [fb.data[o], fb.data[o + 1], fb.data[o + 2]]
        };
        assert_eq!(at(146, 120), [140, 140, 206], "the frame's highlight");
        assert_eq!(at(234, 120), [222, 214, 222], "its light ring");
        assert_eq!(at(238, 120), [41, 49, 49], "and the outline outside it");
        let (cx, cy, ..) = firered_data::party_menu::action_window_rect(6);
        assert_eq!(at((cx + 1) as usize, (cy + 4) as usize), [99, 99, 99], "the ▶");
        let ink = (cx + 8..cx + 60)
            .flat_map(|x| (cy + 2..cy + 14).map(move |y| (x as usize, y as usize)))
            .filter(|&(x, y)| at(x, y) == [99, 99, 99])
            .count();
        assert!(ink > 40, "SUMMARY's ink is drawn ({ink} px)");
    }

    /// ends and the overworld resumes.
    fn drive_live_battle_to_summary(g:&mut FireRedGame) {
        for _ in 0..2000 {
            if g.menu.as_ref().is_some_and(|m|m.move_select.is_some()) {
                pump_summary_tasks(g);
                assert!(g.menu.as_ref().unwrap().summary_in_battle,
                    "live single/double learning uses battle PICK controls");
                return;
            }
            mash_frame(g, GbButton::A);
        }
        panic!("live battle Summary did not open");
    }

    fn finish_live_battle_summary_return(g: &mut FireRedGame) {
        let moves: Vec<_> = g.party.iter().map(|mon| mon.moves.clone()).collect();
        let frame = g.battle.as_ref().map(|b| b.frame);
        let double_phase = g.double_battle.as_ref().map(|b| format!("{:?}", b.phase));
        let result = g.vars.get("VAR_RESULT");
        for _ in 0..2000 {
            if g.menu.is_none() && g.native_battle_reshow.is_none() { return; }
            assert!(g.battle_move_learning, "the battle stays suspended during Summary return");
            assert_eq!(g.party.iter().map(|mon| mon.moves.clone()).collect::<Vec<_>>(), moves,
                "Cmd_yesnoboxlearnmove waits for BattleMainCB2 and the published fade");
            assert_eq!(g.battle.as_ref().map(|b| b.frame), frame);
            assert_eq!(g.double_battle.as_ref().map(|b| format!("{:?}", b.phase)), double_phase);
            assert_eq!(g.vars.get("VAR_RESULT"), result);
            g.update(&InputState::new());
        }
        panic!("live battle Summary did not finish its fade and Reshow");
    }

    /// Story drivers keep their declared attacking moves and select another
    /// move when its PP is spent. Every choice is ordinary pad input; no live
    /// battle state, learning result or script flag is overwritten.
    fn story_battle_step(g: &mut FireRedGame) {
        story_battle_step_with_move(g, None);
    }

    fn story_battle_step_with_move(g: &mut FireRedGame, preferred: Option<&str>) {
        let mut button = GbButton::A;
        if g.native_battle_learn.as_ref().is_some_and(|p| p.projection()["phase"] == "DeleteInput") {
            button = GbButton::B;
        } else if let Some(b) = g.battle.as_ref().filter(|b| b.debug_phase() == "moves") {
            let target = preferred.and_then(|name| b.player.moves.iter().position(|(id, pp)| id == name && *pp > 0))
                .or_else(|| b.player.moves.iter().position(|(_, pp)| *pp > 0));
            if let Some(target) = target {
                let current = b.debug_move_cursor();
                if current % 2 != target % 2 {
                    button = if target % 2 == 0 { GbButton::Left } else { GbButton::Right };
                } else if current / 2 != target / 2 {
                    button = if target < 2 { GbButton::Up } else { GbButton::Down };
                }
            }
        }
        mash_frame(g, button);
    }

    fn run_battle_to_completion(g: &mut FireRedGame) {
        run_battle_to_completion_recording(g,&mut Vec::new());
    }

    fn run_battle_to_completion_recording(g:&mut FireRedGame,seen:&mut Vec<String>) {
        for i in 0..8000 {
            if let Some(b)=g.battle.as_ref() {
                let text=b.message.join(" ");
                if !text.is_empty() && !seen.contains(&text) {seen.push(text);}
            }
            mash_frame(g, GbButton::A);
            if g.battle.is_none() {
                return;
            }
            if i % 250 == 0 {
                if let Some(b) = &g.battle {
                    eprintln!(
                        "frame {i}: over={} enemy={}/{} player={}/{}",
                        b.is_over(), b.enemy.hp, b.enemy.max_hp, b.player.hp, b.player.max_hp
                    );
                }
            }
        }
        panic!("battle did not finish within 8000 frames");
    }

    #[test]
    fn battle_runs_and_returns_to_overworld() {
        // Trigger via grass walk, then mash FIGHT until the battle resolves.
        let mut g = game_on("Route1", 10, 6);
        let mut triggered = false;
        for sweep in 0..40 {
            let dir = if sweep % 2 == 0 { GbButton::Right } else { GbButton::Left };
            step(&mut g, dir, STEP * 7);
            if g.battle.is_some() {
                triggered = true;
                break;
            }
        }
        assert!(triggered, "battle should trigger in Route1 grass");

        run_battle_to_completion(&mut g);
        // Back on the overworld: walking works again, same map, no panic.
        assert!(g.battle.is_none());
        let before = g.actor.tile();
        step(&mut g, GbButton::Down, STEP);
        let _ = before;
        assert_eq!(g.map.name(), "Route1");
    }

    #[test]
    fn battle_won_rewards_and_keeps_party_alive() {
        // Force a battle deterministically, fight it out; the party HP must be
        // in sync with the battle result afterwards (alive unless Lost).
        let mut g = game_on("Route1", 10, 6);
        g.pending_encounter = Some(("PIDGEY".to_string(), 2));
        run_battle_to_completion(&mut g);
        let lead = &g.party[0];
        assert!(lead.hp <= lead.max_hp);
        // After a Lv2 Pidgey fight at worst the lead may faint — but Lost
        // restores HP (whiteout), so the party is always walkable again.
        assert!(lead.hp > 0 || lead.hp == lead.max_hp);
    }

    /// M547: the PP a battle spends lands in the party record. The ROM writes
    /// it the moment the move goes off — `Cmd_ppreduce` decrements
    /// `gBattleMons[].pp` and emits `BtlController_EmitSetMonData`, whose
    /// handler does `SetMonData(&gPlayerParty[monId], MON_DATA_PP1 + slot)`
    /// (battle_script_commands.c:1147-1162, battle_controller_player.c:
    /// 1933-1937). This port keeps a battle copy and a party copy, so the
    /// write-back is explicit.
    #[test]
    fn battle_pp_is_written_back_to_the_party() {
        let mut g = game_on("Route1", 10, 6);
        g.pending_encounter = Some(("PIDGEY".to_string(), 2));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        if let Some(b) = g.battle.as_mut() {
            b.enemy.hp = 1; // one hit ends it
        }
        let before = g.party[0].moves[0].1;
        assert!(before > 0, "the lead has PP to spend");
        choose_move(&mut g, 0);
        finish_turn(&mut g);
        assert!(g.battle.is_none(), "the battle closed");
        assert_eq!(
            g.party[0].moves[0].1,
            before - 1,
            "the spent PP is in the party row"
        );
    }

    /// A held item spent in battle (an eaten berry) is gone from the party
    /// afterwards — the same write-back covers `held_item`.
    #[test]
    fn a_consumed_held_item_leaves_the_party() {
        let mut g = game_on("Route1", 10, 6);
        g.party[0].held_item = Some("ORAN_BERRY".into());
        g.party[0].max_hp = 200;
        g.party[0].hp = 60;
        g.pending_encounter = Some(("PIDGEY".to_string(), 2));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        if let Some(b) = g.battle.as_mut() {
            b.enemy.hp = 1000;
            b.enemy.max_hp = 1000;
            b.enemy.moves = vec![("SPLASH".into(), 40)];
            b.player.hp = 60;
            b.player.max_hp = 200;
        }
        choose_move(&mut g, 1); // GROWL: keep the battle alive for the berry's end-turn slot.
        finish_turn(&mut g);
        assert!(g.battle.is_some(), "the berry turn did not end the battle");
        assert!(g.battle.as_ref().unwrap().player.held_item.is_none());
        g.battle.as_mut().unwrap().enemy.hp = 1;
        choose_move(&mut g, 0);
        finish_turn(&mut g);
        assert!(g.battle.is_none(), "the battle closed");
        // The crisis berry fired at the turn's end (half HP or below).
        assert_eq!(
            g.party[0].held_item, None,
            "the eaten berry left the party row"
        );
    }

    /// The doubles engine's half: a spent PP reaches `g.party` through
    /// `finish_double`.
    fn settle_double_entry(g:&mut FireRedGame) {
        for frame in 0..3000 {
            if g.double_battle.as_ref().is_some_and(|b|matches!(b.phase,crate::double_battle::DPhase::Choose {slot:0}) && b.entry_done()) {return;}
            // The Game opening waits for a fresh acknowledgement of the
            // trainer's challenge; idle frames cannot finish that page.
            let mut input = InputState::new();
            if frame % 2 == 0 { input.press(GbButton::A); }
            g.update(&input);
        }
        panic!("send-out and entry scripts did not reach the doubles menu");
    }

    fn tick_double_resolution(g:&mut FireRedGame,confirm:bool) {
        let mut input=InputState::new();input.begin_frame();
        if confirm {input.press(GbButton::A);}
        let chart=firered_data::TypeChart::load();
        g.double_battle.as_mut().unwrap().update_ui(&g.pokedex,&chart,&input);
    }

    #[test]
    fn doubles_battle_pp_is_written_back_to_the_party() {
        let mut g = facing_route12_couple();
        // Both actives outrun and outlast the couple's level-24 Nidoran, so
        // their own actions get to run (a fainted battler's action is skipped,
        // along with its PP).
        for m in g.party.iter_mut().take(2) {
            m.speed = 200;
            m.max_hp = 300;
            m.hp = 300;
        }
        press(&mut g, GbButton::A);
        field029_drive_until(&mut g, "original contact callback", |g| g.battle.is_some() || g.double_battle.is_some());
        for _ in 0..4 {
            press(&mut g, GbButton::A); // the send-out's pages
        }
        settle_double_entry(&mut g);
        let before: Vec<u8> = g.party.iter().take(2).map(|m| m.moves[0].1).collect();
        // Both foes at 1 HP: one hit each ends the battle.
        {
            let db = g.double_battle.as_mut().unwrap();
            for e in db.enemy.iter_mut() {
                e.mon.hp = 1;
            }
        }
        let c = firered_data::TypeChart::load();
        {
            let d = &g.pokedex;
            let db = g.double_battle.as_mut().unwrap();
            db.choose_action(d, &c, 0, "SCRATCH", 0);
            db.choose_action(d, &c, 1, "TACKLE", 0);
        }
        for _ in 0..4000 {
            if g.double_battle.is_none() {
                break;
            }
            let done = g.double_battle.as_ref().unwrap().phase
                == crate::double_battle::DPhase::Done;
            if done {
                let db = g.double_battle.take().unwrap();
                g.finish_double(db);
                break;
            }
            tick_double_resolution(&mut g,true);
        }
        assert!(g.double_battle.is_none(), "session closed");
        for (i, pp) in before.iter().enumerate() {
            assert_eq!(
                g.party[i].moves[0].1,
                pp - 1,
                "slot {i}'s spent PP is in the party row"
            );
        }
    }

    /// Task_PlayCryWhenReleasedFromBall gives the left mon CRY_MODE_DOUBLES,
    /// then the right mon CRY_MODE_NORMAL after the first cry ends. Each mon
    /// cries once, with the opponent pair preceding the player pair.
    #[test]
    fn doubles_sendout_plays_each_released_mons_cry() {
        let mut g = facing_route12_couple();
        press(&mut g, GbButton::A);
        field029_drive_until(&mut g, "original contact callback", |g| g.battle.is_some() || g.double_battle.is_some());
        assert!(g.double_battle.is_some(), "the couple's battle opens");
        g.sfx.clear();
        let mut cries = Vec::new();
        for frame in 0..3000 {
            let b = g.double_battle.as_ref().unwrap();
            if matches!(b.phase, crate::double_battle::DPhase::Choose { slot: 0 }) && b.entry_done() {
                break;
            }
            let mut input = InputState::new();
            if frame % 2 == 0 { input.press(GbButton::A); }
            g.update(&input);
            // Inspect requests only; no audio output is created by this test.
            cries.extend(g.sfx.recent().iter().filter(|e|
                e.frame == g.sfx.frame() && e.cry_mode.is_some()
            ).cloned());
            assert!(frame < 2999, "opening did not complete");
        }
        assert_eq!(cries.iter().map(|e| (e.name.as_ref(), e.cry_mode, e.pan)).collect::<Vec<_>>(), [
            ("NIDORAN_M", Some("doubles"), 25),
            ("NIDORAN_F", Some("normal"), 25),
            ("CHARMANDER", Some("doubles"), -25),
            ("RATTATA", Some("normal"), -25),
        ]);
        assert!(cries.windows(2).all(|pair| pair[0].frame < pair[1].frame),
            "each release waits for the preceding cry: {cries:?}");
    }

    #[test]
    fn battle_run_option_can_escape() {
        // Player's CHARMANDER (speed 11) outruns a Lv2 PIDGEY (speed 7), so
        // RUN always succeeds (TryRunFromBattle's speed rule).
        let mut g = game_on("Route1", 10, 6);
        g.pending_encounter = Some(("PIDGEY".to_string(), 2));
        let mut input = InputState::new();
        for _ in 0..100 {
            input.begin_frame();
            input.press(GbButton::Right); // cursor onto RUN
            input.press(GbButton::A); // skip intro / confirm RUN / advance
            g.update(&input);
            input.release(GbButton::Right);
            input.release(GbButton::A);
            if g.battle.is_none() && g.map.name() == "Route1" {
                // Battle ended and we're back on the overworld.
                let lead = &g.party[0];
                assert!(lead.hp > 0);
                return;
            }
        }
        panic!("RUN should escape immediately when faster");
    }

    #[test]
    fn party_switch_swaps_only_selected_mons_and_keeps_page_open() {
        let mut g = game_on("Route1", 10, 6);
        g.party.push(firered_data::Mon::new(&g.pokedex, "RATTATA", 3, &["TACKLE"]));
        g.party.push(firered_data::Mon::new(&g.pokedex, "PIDGEY", 4, &["GUST"]));
        // game_on uses debug teleport; a native scene snapshot needs the
        // actual map loader's object identities before the menu is opened.
        g.enter_map("Route1", 10, 6);
        idle_frames(&mut g, 60);
        assert!(g.snapshot_quest_log_objects().is_some());
        // Before game clear, a party action cannot start a new scene. Record
        // into an existing native arrival scene, as the original policy does.
        g.record_quest_log_event(42, &3u16.to_le_bytes());
        assert!(g.quest_log_recording.is_some());
        let before = serde_json::to_value(&g.party).unwrap();
        // Open the start menu (Start) -> Party page (POKéMON row -> A).
        // The root list draws progressively (DoDrawStartMenu): idle out the
        // draw lock before the confirming A press.
        let mut input = InputState::new();
        input.begin_frame();
        input.press(GbButton::Start);
        g.update(&input);
        input.release(GbButton::Start);
        pump_menu(&mut g);
        // The post-starter, pre-dex menu starts with POKEMON.
        menu_cursor_to(&mut g, "POKéMON");
        input.begin_frame();
        input.press(GbButton::A);
        g.update(&input);
        input.release(GbButton::A);
        pump_menu_entry(&mut g); // the page's own load + fade-in (M650)
        // Cursor to slot 2 (Down twice); A opens the per-mon menu, Down + A
        // picks SWITCH and grabs it (the window lists SUMMARY first, then
        // SWITCH — `SetPartyMonFieldSelectionActions`, docs/regression-m452),
        // then move it to slot 0 (Up twice, A).
        for _ in 0..2 {
            tap_frame(&mut g, GbButton::Down);
        }
        input.begin_frame();
        input.press(GbButton::A);
        g.update(&input);
        input.release(GbButton::A);
        input.begin_frame();
        input.press(GbButton::Down);
        g.update(&input);
        input.release(GbButton::Down);
        input.begin_frame();
        input.press(GbButton::A);
        g.update(&input);
        input.release(GbButton::A);
        for _ in 0..2 {
            tap_frame(&mut g, GbButton::Up);
        }
        input.begin_frame();
        input.press(GbButton::A);
        g.update(&input);
        input.release(GbButton::A);
        assert_eq!(g.party[0].species, "PIDGEY", "selected member swaps with the lead");
        assert_eq!(g.party[1].species, "RATTATA", "unselected middle member stays put");
        assert_eq!(g.party[2].species, "CHARMANDER", "lead swaps with selected member");
        let after = serde_json::to_value(&g.party).unwrap();
        assert_eq!(after[0], before[2]);
        assert_eq!(after[1], before[1]);
        assert_eq!(after[2], before[0]);
        let menu = g.menu.as_ref().expect("SwitchPartyMon keeps the party page open");
        assert_eq!(menu.state, crate::battle::MenuState::Party);
        assert_eq!(menu.party_cursor, 2, "FinishTwoMonAction returns to the source slot");
        assert!(menu.party_grab.is_none());
        g.cut_quest_log_recording();
        let events: Vec<_> = g.quest_log.scenes().iter()
            .flat_map(|scene| firered_data::quest_log::decode_script(scene.script()).commands)
            .filter_map(|command| match command {
                firered_data::quest_log::Command::Event { header: 3, payloads, .. } => Some(payloads),
                _ => None,
            }).collect();
        assert_eq!(events, vec![vec![vec![4, 0, 16, 0]]],
            "SetSwitchedPartyOrderQuestLogEvent records destination then source before the swap");
    }

    #[test]
    fn party_switch_quest_log_native_egg_ids_and_scene_start_gate() {
        for cleared in [false, true] {
            let mut g = game_on("Route1", 10, 6);
            g.party = vec![
                firered_data::Mon::new(&g.pokedex, "DEOXYS", 30, &["TACKLE"]),
                firered_data::Mon::new(&g.pokedex, "TREECKO", 5, &["TACKLE"]),
            ];
            g.party[1].is_egg = true;
            g.enter_map("Route1", 10, 6);
            idle_frames(&mut g, 60);
            g.cut_quest_log_recording();
            g.quest_log = Default::default();
            if cleared { g.set_flag("FLAG_SYS_GAME_CLEAR"); }
            let before = serde_json::to_value(&g.party).unwrap();
            g.switch_field_party_mons(0, 0);
            g.switch_field_party_mons(0, 2);
            assert_eq!(serde_json::to_value(&g.party).unwrap(), before);
            assert!(g.quest_log_recording.is_none());
            g.switch_field_party_mons(0, 1);
            assert_eq!(g.party[0].species, "TREECKO");
            assert!(g.party[0].is_egg);
            assert_eq!(g.quest_log_recording.is_some(), cleared,
                "pre-clear party actions require an existing recording scene");
            if !cleared {
                g.record_quest_log_event(42, &3u16.to_le_bytes());
                assert!(g.quest_log_recording.is_some());
                g.switch_field_party_mons(1, 0);
            }
            g.cut_quest_log_recording();
            let events: Vec<_> = g.quest_log.scenes().iter()
                .flat_map(|scene| firered_data::quest_log::decode_script(scene.script()).commands)
                .filter_map(|command| match command {
                    firered_data::quest_log::Command::Event { header: 3, payloads, .. } => Some(payloads),
                    _ => None,
                }).collect();
            assert_eq!(events, vec![vec![vec![0x9c, 1, 0x9a, 1]]],
                "destination EGG=412 then source DEOXYS=410, not dex table indices");
        }
    }

    #[test]
    fn start_menu_native_unlock_flags_control_rows_and_actions() {
        for (dex, pokemon, expected) in [
            (false, false, vec!["BAG", "PLAYER", "SAVE", "OPTION", "EXIT"]),
            (false, true, vec!["POKéMON", "BAG", "PLAYER", "SAVE", "OPTION", "EXIT"]),
            (true, false, vec!["POKéDEX", "BAG", "PLAYER", "SAVE", "OPTION", "EXIT"]),
            (true, true, crate::battle::StartMenu::ROOT_ITEMS.to_vec()),
        ] {
            let mut g = game_on("Route1", 12, 6);
            g.clear_flag("FLAG_SYS_POKEDEX_GET");
            g.clear_flag("FLAG_SYS_POKEMON_GET");
            if dex { g.set_flag("FLAG_SYS_POKEDEX_GET"); }
            if pokemon { g.set_flag("FLAG_SYS_POKEMON_GET"); }
            press(&mut g, GbButton::Start);
            assert_eq!(g.menu.as_ref().unwrap().root_items(), expected.as_slice());
            idle_frames(&mut g, 20);
            let mut fb = FrameBuffer::new(
                dotzuki_engine::render_config::RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                Rgba::BLACK,
            );
            g.draw(&mut fb); // Every unlocked row count must render safely.
            menu_cursor_to(&mut g, "PLAYER");
            press(&mut g, GbButton::A);
            assert!(matches!(g.menu.as_ref().unwrap().state, crate::battle::MenuState::Player));
            press(&mut g, GbButton::B);
            assert_eq!(g.menu.as_ref().unwrap().cursor,
                       expected.iter().position(|row| *row == "PLAYER").unwrap());
            pump_menu(&mut g);
            menu_cursor_to(&mut g, "EXIT");
            press(&mut g, GbButton::A);
            assert!(g.menu.is_none());
        }
    }

    // App029's migrated interaction tests wait on the actual native owners.
    // These bounds are failure guards, not loader/fade duration expectations.
    fn parent029_wait(g: &mut FireRedGame, label: &str, ready: impl Fn(&FireRedGame) -> bool) {
        for _ in 0..4096 {
            if ready(g) { return; }
            g.update(&InputState::new());
        }
        panic!("{label} did not become ready: {}", g.debug_server_state());
    }

    fn parent029_pc_top(g: &mut FireRedGame) {
        parent029_wait(g, "native PlayerPC top input", |g| {
            let pc = g.native_mailbox_debug();
            pc["phase"] == "Field" && pc["controller"]["task"] == "Task_TopMenuHandleInput"
        });
    }

    fn parent029_pc_press(g: &mut FireRedGame, button: GbButton) {
        tap_frame(g, button);
        parent029_wait(g, "native PlayerPC task handoff", |g| {
            if g.native_mailbox.is_none() {
                // Bedroom page0 still needs its first real callback to adopt
                // PlayerPC; a returned field selector is already interactive.
                return !g.pc_menu.as_ref().is_some_and(|pc|
                    pc.kind == PcKind::Bedroom && pc.page == 0 && pc.msgs.is_empty());
            }
            let pc = g.native_mailbox_debug();
            pc["phase"] == "Items"
                || (pc["phase"] == "Field"
                    && pc["controller"]["task"] == "Task_TopMenuHandleInput")
        });
    }

    fn parent029_pc_items(g: &mut FireRedGame) {
        // BedroomPC/PlayerPC first print WhatWouldYouLikeToDo, then create
        // the top menu. Its selected ItemStorage task runs next callback.
        parent029_pc_top(g);
        parent029_pc_press(g, GbButton::A);
        assert!(g.native_mailbox_items_active(), "{}", g.native_mailbox_debug());
        assert_eq!(g.pc_menu.as_ref().unwrap().page, 2, "the real ITEM STORAGE handoff");
    }

    fn parent029_start_ready(g: &mut FireRedGame) {
        parent029_wait(g, "START return callback and input task", |g|
            g.pokedex_entry.is_none() && g.pokedex_screen.is_none() && g.pokedex_return.is_none()
                && g.native_party_bag_parent.is_none()
                && g.menu.as_ref().is_some_and(|m|
                    m.state == crate::battle::MenuState::Root && !m.root_locked()));
    }

    #[test]
    fn start_menu_wraps_and_returns_to_the_native_action_row() {
        use crate::battle::MenuState;
        for (dex, pokemon, safari) in [
            (false,false,false), (false,true,false), (true,false,false),
            (true,true,false), (true,true,true),
        ] {
            let mut g=game_on("Route1",12,6);
            g.clear_flag("FLAG_SYS_POKEDEX_GET");g.clear_flag("FLAG_SYS_POKEMON_GET");
            if dex {g.set_flag("FLAG_SYS_POKEDEX_GET");}
            if pokemon {g.set_flag("FLAG_SYS_POKEMON_GET");}
            g.safari_active=safari;g.safari_steps=600;g.bag.add("POTION",2);
            press(&mut g,GbButton::Start);pump_menu(&mut g);
            let count=g.menu.as_ref().unwrap().root_items().len();
            press(&mut g,GbButton::Up);
            assert_eq!(g.menu.as_ref().unwrap().cursor,count-1,"UP wraps to EXIT");
            press(&mut g,GbButton::Down);
            assert_eq!(g.menu.as_ref().unwrap().cursor,0,"DOWN wraps from EXIT");
            for _ in 0..count {press(&mut g,GbButton::Down);}
            assert_eq!(g.menu.as_ref().unwrap().cursor,0);
            for cancel in [false,true] {
                menu_cursor_to(&mut g,"BAG");let row=g.menu.as_ref().unwrap().cursor;
                press(&mut g,GbButton::A);field_bag_ready(&mut g);
                press(&mut g,GbButton::Down);
                if cancel {
                    let n=field_bag_state(&g)["resources"]["published_bag"]["rows"].as_array().unwrap().len();
                    for _ in 0..n + 1 { tap_frame(&mut g,GbButton::Down); }
                    let h=field_bag_state(&g);
                    assert_eq!(h["bag_row"][0].as_u64().unwrap()+h["bag_scroll"][0].as_u64().unwrap(),n as u64,"the physical CANCEL row");
                    tap_frame(&mut g,GbButton::A);
                    assert!(g.native_party_bag_parent.is_some(),"exit waits for Bag's fade callback");
                    parent029_start_ready(&mut g);
                } else {tap_frame(&mut g,GbButton::B);parent029_start_ready(&mut g);}
                assert_eq!(g.menu.as_ref().unwrap().state,MenuState::Root);
                assert_eq!(g.menu.as_ref().unwrap().cursor,row,"BAG return preserves action identity");
                assert_eq!(g.menu.as_ref().unwrap().fade_y(),0,"return lifts black");
                assert!(g.menu.as_ref().unwrap().message.is_empty(),"page text cannot leak into START");
                pump_menu(&mut g);
            }
            if pokemon {
                menu_cursor_to(&mut g,"POKéMON");let row=g.menu.as_ref().unwrap().cursor;
                press(&mut g,GbButton::A);pump_menu_entry(&mut g);
                tap_frame(&mut g,GbButton::B);parent029_start_ready(&mut g);
                assert_eq!(g.menu.as_ref().unwrap().state,MenuState::Root);
                assert_eq!(g.menu.as_ref().unwrap().cursor,row,"POKéMON return preserves action identity");
                assert_eq!(g.menu.as_ref().unwrap().fade_y(),0,"party return lifts black");
                pump_menu(&mut g);
            }
            if dex {
                g.dex_seen.push("CHARMANDER".into());
                menu_cursor_to(&mut g,"POKéDEX");let row=g.menu.as_ref().unwrap().cursor;
                tap_frame(&mut g,GbButton::A);
                parent029_wait(&mut g,"native POKéDEX input",|g|
                    g.pokedex_screen.as_ref().is_some_and(|dex|dex.input_ready()));
                tap_frame(&mut g,GbButton::Down);tap_frame(&mut g,GbButton::B);
                parent029_start_ready(&mut g);
                assert_eq!(g.menu.as_ref().unwrap().state,MenuState::Root);
                assert_eq!(g.menu.as_ref().unwrap().cursor,row,"POKéDEX return preserves action identity");
                pump_menu(&mut g);
            }
            let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(
                SCREEN_W as u32,SCREEN_H as u32),Rgba::BLACK);g.draw(&mut fb);
            press(&mut g,GbButton::B);assert!(g.menu.is_none());
        }
    }

    #[test]
    fn start_menu_return_lifts_black_and_blocks_input_through_redraw_and_fade() {
        let mut g = game_on("Route1", 12, 6);
        g.set_flag("FLAG_SYS_POKEDEX_GET");
        field_bag_root(&mut g);
        let position = g.actor.tile();
        tap_frame(&mut g, GbButton::B);
        let mut saw_black = false;
        let mut saw_return_fade = false;
        let mut frames = 0;
        while g.native_party_bag_parent.is_some() || g.menu.as_ref().is_none_or(|m|
            m.state != crate::battle::MenuState::Root || m.root_locked()) {
            let h = field_bag_state(&g);
            let returning = h["field_bag"]["stage"] == "Returning";
            let y = if returning { h["field_bag"]["transition_fade"][0].as_u64() }
                else { h["resources"]["fade"]["visible_bg"].as_u64() };
            saw_black |= y == Some(16);
            saw_return_fade |= returning && y.is_some_and(|y| (1..16).contains(&y));
            let mut up = InputState::new();
            up.press(GbButton::Up);
            g.update(&up);
            if let Some(m) = g.menu.as_ref().filter(|m| m.state == crate::battle::MenuState::Root) {
                assert_eq!(m.root_items()[m.cursor], "BAG", "input waits for the return callback");
            }
            assert_eq!(g.actor.tile(), position, "held direction cannot move the field under a return");
            frames += 1;
            assert!(frames < 200);
        }
        assert!(saw_black && saw_return_fade);
        assert_eq!(g.menu.as_ref().unwrap().fade_y(), 0);
        let mut fb = fb240();
        g.draw(&mut fb);
        assert!(fb.data.chunks_exact(4).filter(|p| p[..3] != [0, 0, 0]).count() > 5000,
            "field and root are visible after returning");
        press(&mut g, GbButton::Up);
        assert_eq!(g.menu.as_ref().unwrap().cursor, 1);
    }

    #[test]
    fn start_menu_opens_and_shows_party() {
        // Start opens the menu; A on POKéMON opens the party status page; B
        // returns to the root; B again closes.
        let mut g = game_on("PalletTown", 8, 9);
        press(&mut g, GbButton::Start);
        assert!(g.menu.is_some());

        menu_cursor_to(&mut g, "POKéMON");
        press(&mut g, GbButton::A); // POKéMON
        pump_menu_entry(&mut g); // the page's own load + fade-in (M650)
        assert!(matches!(
            g.menu.as_ref().map(|m| &m.state),
            Some(crate::battle::MenuState::Party)
        ));

        // M444: the page is the ROM's party screen (single layout): the
        // cursor slot's box carries its "current selection" bank.
        use dotzuki_engine::render_config::RenderConfig;
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        let sel = firered_data::party_menu::colour(7 * 16 + 5);
        let cursor_px = (24..80usize)
            .flat_map(|y| (8..88usize).map(move |x| (x, y)))
            .filter(|(x, y)| {
                let o = (y * SCREEN_W as usize + x) * 4;
                fb.data[o..o + 3] == sel
            })
            .count();
        assert!(cursor_px > 500, "the party screen drew ({cursor_px} px)");

        press(&mut g, GbButton::B); // back to root (through the closing fade)
        idle_frames(&mut g, 14);
        assert!(matches!(
            g.menu.as_ref().map(|m| &m.state),
            Some(crate::battle::MenuState::Root)
        ));

        pump_menu(&mut g); // the root draw ritual locks input again
        press(&mut g, GbButton::B); // close
        assert!(g.menu.is_none());

        // Walking resumes after close.
        let x_before = g.actor.tile().0;
        step(&mut g, GbButton::Right, STEP);
        assert_ne!(g.actor.tile().0, x_before);
    }

    #[test]
    fn start_menu_exit_entry_closes() {
        let mut g = game_on("PalletTown", 8, 9);
        press(&mut g, GbButton::Start);
        menu_cursor_to(&mut g, "EXIT");
        press(&mut g, GbButton::A);
        assert!(g.menu.is_none());
    }

    /// TRAINER CARD page (decomp STARTMENU_PLAYER): shows the badge roster;
    /// granted badge flags light their badge, B returns to the root menu.
    #[test]
    fn trainer_card_shows_badges() {
        let mut g = game_on("PalletTown", 8, 9);
        g.set_flag("FLAG_BADGE02_GET");
        g.set_flag("FLAG_BADGE01_GET");
        press(&mut g, GbButton::Start);
        menu_cursor_to(&mut g, "PLAYER");
        press(&mut g, GbButton::A);
        assert!(matches!(
            g.menu.as_ref().map(|m| &m.state),
            Some(crate::battle::MenuState::Player)
        ));
        press(&mut g, GbButton::B); // back to root, cursor stays on PLAYER
        assert!(matches!(
            g.menu.as_ref().map(|m| &m.state),
            Some(crate::battle::MenuState::Root)
        ));
        assert_eq!(g.menu.as_ref().unwrap().cursor, 2, "post-starter pre-dex PLAYER row");
        press(&mut g, GbButton::B);
        assert!(g.menu.is_none());
    }

    /// Press A (or B, to back out of a sub-menu) until the action menu is up.
    /// Wait for actual opening/turn controllers, including the native sprite
    /// slide, text and send-out tasks, instead of the former SEND_OUT_LEN timer.
    fn march_to_menu(g: &mut FireRedGame) {
        for _ in 0..16000 {
            let Some(b) = g.battle.as_ref() else { return };
            if b.debug_phase_is_menu() {
                return;
            }
            let key = if b.debug_phase_is_resolving_or_submenu() {
                GbButton::B
            } else {
                GbButton::A
            };
            mash_frame(g, key);
        }
        panic!("battle did not reach its action menu: {}", g.debug_state());
    }

    /// Drive the battle UI: intro → FIGHT → move slot `mv_index` (0-based).
    /// Returns false if the battle ended during the sequence.
    fn choose_move(g: &mut FireRedGame, mv_index: usize) -> bool {
        // Intro (through the send-out) → menu.
        march_to_menu(g);
        if g.battle.is_none() {
            return false;
        }
        // FIGHT → move select.
        tap_frame(g, GbButton::A);
        if g.battle.is_none() {
            return false;
        }
        // Walk the grid onto mv_index.
        battle_move_to(g, mv_index);
        // Confirm the move.
        tap_frame(g, GbButton::A);
        !g.battle.is_none()
    }

    /// Press A until all pre-computed steps of the current turn replay (stops
    /// once back at the action menu — no runaway turn-chaining).
    fn finish_turn(g: &mut FireRedGame) {
        // A turn is both sides' strikes, and each one now runs its own chain
        // (M867: `attackstring` → `waitanimation` → the damage beats →
        // `resultmessage`, so the animation is *waited out* rather than cut by
        // the message clock) plus the battle's own exit fade
        // (`BeginFastPaletteFade`, 16 frames — M715) and the 6-frame turn
        // handoff + native AttackPrefix scripts. 1000 frames covers a full
        // turn and victory exit fade with the longest ported move animations.
        for _ in 0..1000 {
            if let Some(b) = g.battle.as_ref() {
                // A battle that already has its outcome is on its way out (the
                // exit fade, M715) — step until it is gone rather than
                // stopping at the phase's own menu reading.
                if !b.is_over() && b.debug_phase_is_menu() {
                    return;
                }
            } else {
                return;
            }
            mash_frame(g, GbButton::A);
        }
    }

    /// Choose an action from the battle menu: 0 FIGHT, 1 BAG, 2 SWITCH, 3 RUN.
    /// Works from any phase: intro → menu, sub-menus → back to menu first.
    fn battle_action(g: &mut FireRedGame, action: usize) -> bool {
        // Advance to the main menu: the intro (lead-in, greeting, send-out) or
        // a sub-menu back out.
        march_to_menu(g);
        if g.battle.is_none() {
            return false;
        }
        battle_action_to(g, action);
        tap_frame(g, GbButton::A);
        !g.battle.is_none()
    }

    /// Walk the action menu's two-bit grid onto `want` (0 FIGHT, 1 BAG,
    /// 2 POKéMON, 3 RUN). UP and LEFT are refused while their bit is already
    /// clear and nothing wraps, so each axis is stepped only when it has to
    /// change (`HandleInputChooseAction`, battle_controller_player.c:246-285).
    fn battle_action_to(g: &mut FireRedGame, want: usize) {
        let cur = g.battle.as_ref().map(|b| b.debug_action_cursor()).unwrap_or(0);
        if (cur & 2) != (want & 2) {
            press(g, if want & 2 != 0 { GbButton::Down } else { GbButton::Up });
        }
        if (cur & 1) != (want & 1) {
            press(g, if want & 1 != 0 { GbButton::Right } else { GbButton::Left });
        }
    }

    /// The same walk over the move list's own two-bit cursor — bit 0 the
    /// column, bit 1 the row, with DOWN/RIGHT count-checked against the
    /// moveset (`HandleInputChooseMove`, battle_controller_player.c:511-564).
    /// A refused DOWN is routed through the column first: with three moves,
    /// DOWN from the top-right slot is refused, LEFT then DOWN is not.
    fn battle_move_to(g: &mut FireRedGame, want: usize) {
        for _ in 0..4 {
            let cur = g.battle.as_ref().map(|b| b.debug_move_cursor()).unwrap_or(0);
            if cur == want {
                return;
            }
            let moves_n = g.battle.as_ref().map(|b| b.debug_move_count()).unwrap_or(1);
            if (cur & 2) != (want & 2) {
                if want & 2 == 0 {
                    press(g, GbButton::Up);
                } else if (cur ^ 2) < moves_n {
                    press(g, GbButton::Down);
                } else {
                    press(g, GbButton::Left);
                }
            } else if (cur & 1) != (want & 1) {
                press(g, if want & 1 != 0 { GbButton::Right } else { GbButton::Left });
            }
        }
        let cur = g.battle.as_ref().map(|b| b.debug_move_cursor()).unwrap_or(0);
        assert_eq!(cur, want, "the move list did not reach slot {want}");
    }

    /// The battle bag's own presses (M546): BAG from the action menu, flip to
    /// the item's pocket tab, walk to its row, then the A menu's USE
    /// (`OpenContextMenu` → `Task_ItemMenuAction_BattleUse`). The bag screen
    /// is the field's own, so only one pocket shows at a time.
    fn battle_bag_use(g: &mut FireRedGame, name: &str) {
        // The caller may already have opened the bag (`battle_action(&mut g,
        // 1)`) or may be anywhere from the send-out on. The bit-grid walk
        // lands on BAG whatever the action cursor was left on.
        if g.battle.as_ref().map(|b| b.debug_phase()) != Some("bag") {
            march_to_menu(g);
            if g.battle.is_none() {
                return;
            }
            battle_action_to(g, 1); // BAG
            press(g, GbButton::A);
        }
        let items = firered_data::ItemDb::shared();
        let pocket = crate::battle::StartMenu::pocket_of(items, name);
        // L/R flip the pocket tab to the item's own (the bag opens on ITEMS).
        for _ in 0..pocket {
            press(g, GbButton::Right);
        }
        let row = {
            let b = g.battle.as_ref().unwrap();
            assert_eq!(
                b.bag_state.pocket,
                pocket,
                "the tab followed the item (phase {:?})",
                b.debug_phase(),
            );
            b.bag_state
                .rows(&b.bag, items)
                .iter()
                .position(|(n, _)| n == name)
                .unwrap_or_else(|| panic!("{name} is in pocket {pocket}"))
        };
        for _ in 0..row {
            press(g, GbButton::Down);
        }
        press(g, GbButton::A); // the row's A menu
        press(g, GbButton::A); // USE
    }

    #[test]
    fn potion_heals_in_battle() {
        // Let the enemy damage us, then use a POTION; HP must rise.
        let mut g = game_on("Route1", 10, 6);
        g.pending_encounter = Some(("PIDGEY".to_string(), 4));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        // Take two hits (FIGHT with SCRATCH; the enemy strikes back each time).
        choose_move(&mut g, 0);
        finish_turn(&mut g);
        choose_move(&mut g, 0);
        finish_turn(&mut g);
        let hp_before = g.battle.as_ref().map(|b| b.player.hp).unwrap_or(999);
        assert_eq!(g.bag.count("POTION"), 3);
        battle_bag_use(&mut g, "POTION");
        // M868: the battle bag hands the item to the party screen, which asks
        // which mon; the pick then crawls the box's HP one point a frame
        // (`Task_PartyMenuModifyHP`, party_menu.c:1674-1690) and leaves the
        // restored-HP line up for a press.
        press(&mut g, GbButton::A);              // pick the lead
        for _ in 0..40 {
            idle_frames(&mut g, 1);              // the crawl lands
        }
        finish_turn(&mut g);
        let hp_after = g.battle.as_ref().map(|b| b.player.hp).unwrap_or(999);
        assert!(hp_after > hp_before, "potion must heal ({hp_before} -> {hp_after})");
        assert_eq!(g.bag.count("POTION"), 2);
    }

    #[test]
    fn pokeball_captures_wild_mon() {
        // Weaken + sleep the enemy, throw a ball: must capture and join the party.
        let mut g = game_on("Route1", 10, 6);
        g.pending_encounter = Some(("RATTATA".to_string(), 2));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        if let Some(b) = g.battle.as_mut() {
            b.debug_set_enemy_status(firered_data::StatusCondition::Sleep(5));
            b.enemy.hp = 2;
        }
        assert_eq!(g.bag.count("POKE_BALL"), 5);
        battle_bag_use(&mut g, "POKE_BALL");
        assert!(g.bag.count("POKE_BALL") == 4, "ball consumed");
        finish_turn(&mut g);
        // The catch step sets outcome Won; next frames end the battle and add
        // the mon to the party.
        if g.battle.is_none() {
            assert!(g.party.len() >= 2, "caught mon must join the party");
            assert_eq!(g.party[1].species, "RATTATA");
        } else {
            // Battle still resolving: finish it.
            run_battle_to_completion(&mut g);
            assert!(g.party.len() >= 2, "caught mon must join the party");
            assert_eq!(g.party[1].species, "RATTATA");
        }
    }
