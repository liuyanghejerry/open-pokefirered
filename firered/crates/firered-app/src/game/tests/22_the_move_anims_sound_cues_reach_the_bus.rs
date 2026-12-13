
    #[test]
    fn the_move_anims_sound_cues_reach_the_bus() {
        // A move script's `playsewithpan` is `PlaySE1WithPanning` in the
        // interpreter; SCRATCH's own cue is SE_M_SCRATCH (148) panned to the
        // target (63).
        let mut g = game_on("Route1", 10, 6);
        // This test observes the player's animation within 400 frames;
        // keep the actor faster than the newly generated wild mon.
        g.party[0] = firered_data::Mon::new(&g.pokedex, "CHARMANDER", 50, &["SCRATCH"]);
        g.pending_encounter = Some(("RATTATA".to_string(), 5));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        assert!(g.battle.as_ref().unwrap().player.speed > g.battle.as_ref().unwrap().enemy.speed,
            "the audio fixture must play the player's move first");
        g.sfx.clear();
        choose_move(&mut g, 0);
        // The animation needs its own frames: idling lets the script play
        // out (the turn's steps advance on their own 60-frame timer).
        pump_frames(&mut g, 400);
        let cue = g
            .sfx
            .recent()
            .iter()
            .find(|e| e.source == crate::sfx::SfxSource::MoveAnim && e.id == 148)
            .unwrap_or_else(|| {
                panic!(
                    "the animation's cue should be in the log: {:?}",
                    g.sfx.recent().iter().map(|e| e.name.as_ref()).collect::<Vec<_>>()
                )
            });
        assert_eq!(cue.id, 148);
        assert_eq!(cue.name, "SE_M_SCRATCH");
        assert_eq!(cue.pan, crate::sfx::SOUND_PAN_TARGET);
        assert_eq!(cue.volume, 110, "se_m_scratch's own -V110");
        // M555 rendered the move scripts' own sounds, so the cue has a sample
        // behind it (`AudioOut::play_id` finds it by the same id).
        assert!(
            firered_data::sfx::se_for(cue.id).is_some(),
            "SE_M_SCRATCH should have a rendered sample"
        );
    }

    /// M554: the move animations' own cries (`SoundTask_PlayCry*`,
    /// src/battle_anim_sound_tasks.c:126-300) reach the bus with the
    /// battler's species and the animation's own panning. Howl's is a single
    /// high-pitched cry; Growl's `SoundTask_PlayDoubleCry` is two — and the
    /// second only lands once the first has run its length, so seeing both
    /// proves the delayed cue fires.
    #[test]
    fn the_move_anims_own_cries_reach_the_bus() {
        let cry_of = |g: &FireRedGame, mode: &str| -> Vec<(String, i8)> {
            g.sfx
                .recent()
                .iter()
                .filter(|e| e.cry_mode == Some(mode))
                .map(|e| (e.name.to_string(), e.pan))
                .collect()
        };
        let mut g = game_on("Route1", 10, 6);
        // This test observes the player's animation within 400 frames;
        // keep the actor faster than the newly generated wild mon.
        g.party[0] = firered_data::Mon::new(&g.pokedex, "CHARMANDER", 50, &["HOWL"]);
        g.pending_encounter = Some(("RATTATA".to_string(), 5));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        assert!(g.battle.as_ref().unwrap().player.speed > g.battle.as_ref().unwrap().enemy.speed,
            "the audio fixture must play the player's move first");
        g.sfx.clear();
        choose_move(&mut g, 0);
        pump_frames(&mut g, 400);
        let high = cry_of(&g, "high-pitch");
        assert_eq!(high.len(), 1, "Howl's one cry: {:?}", g.sfx.recent().len());
        assert_eq!(high[0], ("CHARMANDER".to_string(), crate::sfx::SOUND_PAN_ATTACKER));

        let mut g = game_on("Route1", 10, 6);
        // This test observes the player's animation within 400 frames;
        // keep the actor faster than the newly generated wild mon.
        g.party[0] = firered_data::Mon::new(&g.pokedex, "CHARMANDER", 50, &["GROWL"]);
        g.pending_encounter = Some(("RATTATA".to_string(), 5));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        assert!(g.battle.as_ref().unwrap().player.speed > g.battle.as_ref().unwrap().enemy.speed,
            "the audio fixture must play the player's move first");
        g.sfx.clear();
        choose_move(&mut g, 0);
        pump_frames(&mut g, 400);
        let first = cry_of(&g, "growl-1");
        let second = cry_of(&g, "growl-2");
        assert_eq!(
            (first.len(), second.len()),
            (1, 1),
            "the double cry's two halves: {:?}",
            g.sfx.recent().iter().map(|e| e.cry_mode).collect::<Vec<_>>()
        );
        assert_eq!(first[0], ("CHARMANDER".to_string(), crate::sfx::SOUND_PAN_ATTACKER));
        assert_eq!(second[0], first[0]);
        // The second half waits out the first cry's actual m4a link length
        // (16 frames for Charmander Growl1, vs CRY_HOLD_FRAMES fallback).
        let ev = |mode: &str| {
            g.sfx
                .recent()
                .iter()
                .find(|e| e.cry_mode == Some(mode))
                .unwrap()
                .frame
        };
        assert!(
            ev("growl-2") - ev("growl-1") >= 15,
            "growl-1 at {}, growl-2 at {}",
            ev("growl-1"),
            ev("growl-2")
        );
    }

    /// M555: the maps the port can walk into all have a rendered BGM loop —
    /// the header's `music` id resolves to a `mus_*` WAV, so an entry really
    /// sounds instead of landing on an unrendered id. The handful of maps
    /// outside the set is MUS_NONE alone (silence by definition) — M556
    /// rendered the Sevii islands, the link rooms, the Trainer Tower and the
    /// slow-pallet variant that were the gaps before.
    #[test]
    fn every_maps_music_id_has_a_rendered_loop() {
        use firered_data::maps::GameMap;
        use firered_data::sfx;
        // M556 renders the rest of the table, so the only map music without
        // a loop left is MUS_NONE itself (silence by definition).
        const UNRENDERED: [&str; 1] = ["MUS_NONE"];
        let maps = GameMap::available();
        assert!(maps.len() > 400, "{} maps", maps.len());
        let mut ids = std::collections::BTreeSet::new();
        let mut covered = 0usize;
        let mut gaps: Vec<(String, String)> = Vec::new();
        for m in maps {
            let name = GameMap::music(m);
            if !ids.insert(name) {
                continue;
            }
            if name == "MUS_NONE" {
                // `PlayBGM(MUS_NONE)` becomes mus_dummy (silence), not a loop.
                gaps.push((m.to_string(), name.to_string()));
                continue;
            }
            let id = sfx::id_of(name).unwrap_or_else(|| panic!("{name} is a song id"));
            match sfx::music_for(id) {
                Some(_) => covered += 1,
                None => {
                    assert!(
                        UNRENDERED.contains(&name),
                        "{m} wants {name}, which has no rendered loop"
                    );
                    gaps.push((m.to_string(), name.to_string()));
                }
            }
        }
        // 34 of the maps' 35 distinct ids sound (M555 had 24): the Sevii
        // islands, the link rooms, the Trainer Tower, the slow-pallet variant
        // and the Game Corner's neighbours all rendered this round.
        assert!(covered >= 34, "only {covered} map ids render: {gaps:?}");
        for name in [
            "MUS_LAVENDER", "MUS_OAK_LAB", "MUS_ROUTE11", "MUS_ROUTE24",
            "MUS_POKE_MANSION", "MUS_CELADON", "MUS_GYM", "MUS_POKE_CENTER",
            // M556's own: the post-game islands and the link rooms.
            "MUS_SEVII_123", "MUS_SEVII_45", "MUS_SEVII_67", "MUS_SEVII_CAVE",
            "MUS_SEVII_DUNGEON", "MUS_SEVII_ROUTE", "MUS_UNION_ROOM",
            "MUS_NET_CENTER", "MUS_TRAINER_TOWER", "MUS_SLOW_PALLET",
        ] {
            let id = sfx::id_of(name).unwrap();
            assert!(sfx::music_for(id).is_some(), "{name} has no loop");
        }
    }

    #[test]
    fn entering_a_map_requests_its_music() {
        // `Overworld_PlaySpecialMapMusic` → `PlayNewMapMusic` →
        // `PlayBGM(sCurrentMapMusic)` (src/overworld.c:996-1044,
        // src/sound.c:75-88) with the map header's own `music` field.
        let mut g = game_on("PalletTown", 8, 9);
        g.sfx.clear();
        g.enter_map("Route1", 10, 6);
        idle_frames(&mut g,1); // MapMusicMain follows the map load callback.
        let e = g
            .sfx
            .last_from(crate::sfx::SfxSource::PlayBgm)
            .expect("the map load asks for music");
        assert_eq!(e.name, "MUS_ROUTE1");
        assert_eq!(e.starting_player(), Some(0), "BGM runs on the BGM player");

        g.enter_map("PalletTown", 8, 9);
        idle_frames(&mut g,1);
        assert_eq!(
            g.sfx.last_from(crate::sfx::SfxSource::PlayBgm).unwrap().name,
            "MUS_PALLET"
        );

        // What the debug server sees, and `PlayBGM`'s MUS_NONE → mus_dummy
        // (id 0) rule.
        let v = g.debug_server_state();
        assert!(v["sfx"]
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x["source"] == "play-bgm" && x["name"] == "MUS_PALLET"));
        assert_eq!(g.sfx.bgm_request(firered_data::sfx::MUS_NONE).name, "MUS_DUMMY");
    }

    #[test]
    fn pushing_into_an_obstacle_bumps_the_walk_in_place_pose() {
        // `PlayerNotOnBikeCollide` → `PlayCollisionSoundIfNotFacingWarp` →
        // `PlaySE(SE_WALL_HIT)` (src/field_player_avatar.c:884-888, 1013-1035)
        // and its collide action, once per bump cycle while the direction is
        // held. On foot that action is the *slow* walk-in-place:
        // `GetWalkInPlaceSlowMovementAction`, `InitMoveInPlace(..., 32)`
        // (:6161-6165) whose Step1 bumps `animDelayCounter` on odd frames
        // (:6153-6159) so the sprite anim runs at half speed — [step 16][still
        // 16] per cycle, the step pose first.
        let mut g = game_on("Route1", 10, 6);
        let (x, y) = g.actor.tile();
        let (dir, button, blocked) = [
            (Direction::Up, GbButton::Up, (x, y - 1)),
            (Direction::Down, GbButton::Down, (x, y + 1)),
            (Direction::Left, GbButton::Left, (x - 1, y)),
            (Direction::Right, GbButton::Right, (x + 1, y)),
        ]
        .into_iter()
        .find(|(d, _, (nx, ny))| g.map.is_blocked(*nx, *ny) && !g.facing_warp_tile(*d))
        .expect("the spawn tile has a blocked neighbour");
        // Facing the obstacle already: a press that turns spends the turn beat
        // first, and that beat's [step 4][still 4] would sit in front of the
        // bump's own pose (M994).
        g.actor.set_facing(dir);
        g.sfx.clear();
        let mut input = InputState::new();
        input.press(button);
        let mut drawn: Vec<usize> = Vec::new();
        for _ in 0..64 {
            input.begin_frame();
            g.update(&input);
            drawn.push(g.player_frame().0);
        }
        assert_eq!(g.actor.tile(), (x, y), "pushed into it without moving");
        // The bump faces the obstacle and leads with the leg the walk rhythm
        // is on — leg A here, this facing's own frames (`facing_frames`): the
        // player has not walked, so nothing has spent the map-load leg yet.
        // The beat then hands the next one the *other* leg: measured off the
        // ROM, two beats back to back draw `[walk_b][still][walk_a][still]`
        // (docs/regression-m998 §1 — the sprite is left paused on the still of
        // the leg it used, which `SetStepAnimHandleAlternation` maps to the
        // opposite leg, :4747-4764).
        let (idle, leg, other, _) = facing_frames(dir);
        assert_eq!(&drawn[0..16], &[leg; 16], "the step pose for sixteen frames");
        assert_eq!(&drawn[16..32], &[idle; 16], "then the still for sixteen");
        assert_eq!(&drawn[32..48], &[other; 16], "the next cycle steps the other leg");
        assert_eq!(&drawn[48..64], &[idle; 16], "…and rests on the still");
        let bumps: Vec<u32> = g
            .sfx
            .recent()
            .iter()
            .filter(|e| e.name == "SE_WALL_HIT")
            .map(|e| e.frame)
            .collect();
        assert!(bumps.len() >= 2, "the bump repeats while held: {bumps:?}");
        assert_eq!(bumps[1] - bumps[0], BUMP_FRAMES, "one cue per bump cycle");
        assert_eq!(BUMP_FRAMES, 32, "on foot that cycle is the slow action's");
        assert_eq!(dir, g.actor.facing(), "the push faces the obstacle");

        // …and the beat *holds* the pad while it plays: the collide's
        // walk-in-place is a held movement and `TryInterruptObjectEventSpecialAnim`
        // (src/field_player_avatar.c:147-172) swallows the input — except that
        // the *on-foot* collide is the slow walk-in-place, whose id (0x21-0x24)
        // sits inside the band that a different direction cancels
        // (`> MOVEMENT_ACTION_WALK_FAST_RIGHT` 0x20, `< MOVEMENT_ACTION_WALK_IN_PLACE_NORMAL_DOWN`
        // 0x25). So: same way (or a released pad) waits the beat out; a
        // different way clears it and turns at once.
        let away = [
            (Direction::Up, GbButton::Up, (x, y - 1)),
            (Direction::Down, GbButton::Down, (x, y + 1)),
            (Direction::Left, GbButton::Left, (x - 1, y)),
            (Direction::Right, GbButton::Right, (x + 1, y)),
        ]
        .into_iter()
        .find(|(d, _, (nx, ny))| *d != dir && !g.map.is_blocked(*nx, *ny) && !g.facing_warp_tile(*d))
        .expect("a free neighbour to turn into");
        // Mid-beat (the 64 frames above end at a beat boundary, so run half a
        // beat more) with the pad released: the beat plays its remaining
        // sixteen frames out and the player stays put.
        for _ in 0..16 {
            input.begin_frame();
            g.update(&input);
        }
        assert_eq!(g.bump_frames, 16, "half a beat still owed");
        let mut wait_input = InputState::new();
        let mut waited = 0;
        while g.bump_frames > 0 && waited < 40 {
            wait_input.begin_frame();
            g.update(&wait_input);
            waited += 1;
        }
        assert_eq!(
            waited, 17,
            "the released pad waited the beat's sixteen frames plus the wrap: {waited}"
        );
        assert_eq!(g.actor.tile(), (x, y), "…and the player with it");

        // A fresh beat, then a different way halfway through: it clears the
        // bump on that frame and the player turns and walks it.
        let mut again = InputState::new();
        again.press(button);
        for _ in 0..8 {
            again.begin_frame();
            g.update(&again);
        }
        assert_eq!(g.bump_frames, 8, "half a beat in");
        let mut away_input = InputState::new();
        away_input.press(away.1);
        away_input.begin_frame();
        g.update(&away_input);
        assert_eq!(g.bump_frames, 0, "the different way cleared the bump");
        assert_eq!(g.actor.facing(), away.0, "…and turned on that frame");
        for _ in 0..20 {
            away_input.begin_frame();
            g.update(&away_input);
        }
        assert_ne!(g.actor.tile(), (x, y), "then walks it");

        // The bike's collide action is the *normal* walk-in-place
        // (`PlayerOnBikeCollide`, :878-882 → `InitMoveInPlace(..., 16)`,
        // :6185-6190): the same cue and pose on a sixteen-frame cycle, [step
        // 8][still 8].
        let mut b = game_on("Route1", 10, 6);
        b.bike_riding = true;
        b.actor.set_facing(dir); // already facing it: no `BikeInputHandler` turn
        b.sfx.clear();
        let mut bike_input = InputState::new();
        bike_input.press(button);
        let mut bike_drawn: Vec<usize> = Vec::new();
        for _ in 0..32 {
            bike_input.begin_frame();
            b.update(&bike_input);
            bike_drawn.push(b.player_frame().0);
        }
        assert_eq!(&bike_drawn[0..8], &[leg; 8], "the bike bumps 8/8");
        assert_eq!(&bike_drawn[8..16], &[idle; 8]);
        // …and the next cycle takes the other leg, like the slow one: the bike's
        // collide is `InitMoveInPlace` too, the same alternation (:4747-4764).
        assert_eq!(&bike_drawn[16..24], &[other; 8], "…on a sixteen-frame cycle");
        let bike_bumps: Vec<u32> = b
            .sfx
            .recent()
            .iter()
            .filter(|e| e.name == "SE_WALL_HIT")
            .map(|e| e.frame)
            .collect();
        assert!(bike_bumps.len() >= 2, "the bike's cue repeats: {bike_bumps:?}");
        assert_eq!(bike_bumps[1] - bike_bumps[0], BIKE_BUMP_FRAMES);
        // The lock is the action's own length, so the bike's turn waits eight
        // frames where the walk-in-place waits sixteen.
        let bike_away = [
            (Direction::Up, GbButton::Up, (x, y - 1)),
            (Direction::Down, GbButton::Down, (x, y + 1)),
            (Direction::Left, GbButton::Left, (x - 1, y)),
            (Direction::Right, GbButton::Right, (x + 1, y)),
        ]
        .into_iter()
        .find(|(d, _, (nx, ny))| {
            *d != dir && !b.map.is_blocked(*nx, *ny) && !b.facing_warp_tile(*d)
        })
        .expect("a free neighbour to turn into");
        for _ in 0..8 {
            bike_input.begin_frame();
            b.update(&bike_input);
        }
        let mut bike_turn = InputState::new();
        bike_turn.press(bike_away.1);
        let mut bike_locked = 0;
        for frame in 0..24 {
            bike_turn.begin_frame();
            b.update(&bike_turn);
            if b.actor.facing() == dir {
                bike_locked = frame + 1;
            }
        }
        assert_eq!(bike_locked, 8, "the bike's beat locks its own sixteen frames");
        assert_eq!(b.actor.facing(), bike_away.0, "…then turns");
    }

    /// The boulder push locks the whole *field*, not just its sixteen-frame
    /// in-place: `DoBoulderInit` sets `gPlayerAvatar.preventStep` and calls
    /// `LockPlayerFieldControls` (src/field_player_avatar.c:1420-1425), and
    /// `DoBoulderFinish` clears both (:1454-1455) — `overworld.c:1397-1403`
    /// gates `ProcessPlayerFieldInput` *and* `player_step` on that flag, so no
    /// turn, no walk and no A-press until the boulder has landed. The push is
    /// the boulder's own step: the ROM's `GetWalkSlowerMovementAction` moves a
    /// pixel on every even `tDelay` (`UpdateWalkSlowerAnim`,
    /// src/event_object_movement.c:8959-8973). tDelay0 moves immediately,
    /// so sprite callbacks1..31 complete the tile, task32 unlocks, and CB1
    /// reads the pad again in callback33 (independent original-C closure in
    /// recreation-navel-rock/oracle/movement-task-order-original-001).
    #[test]
    fn a_boulder_push_holds_the_field_until_it_lands() {
        let mut g = game_on("VictoryRoad_3F", 34, 18);
        g.set_flag("FLAG_SYS_USE_STRENGTH");
        let (x, y) = g.actor.tile();
        let away = [
            (Direction::Up, GbButton::Up, (x, y - 1)),
            (Direction::Down, GbButton::Down, (x, y + 1)),
            (Direction::Left, GbButton::Left, (x - 1, y)),
            (Direction::Right, GbButton::Right, (x + 1, y)),
        ]
        .into_iter()
        .find(|(d, _, (nx, ny))| {
            *d != Direction::Left && !g.map.is_blocked(*nx, *ny) && !g.facing_warp_tile(*d)
        })
        .expect("a free neighbour to turn into");

        // Walk the push out with the pad held: the push starts on the frame the
        // collide resolves and runs until the boulder lands. The walker faces
        // west already (a press that *turns* would spend the turn beat first,
        // M994).
        g.actor.set_facing(Direction::Left);
        let mut input = InputState::new();
        input.press(GbButton::Left);
        let (mut first, mut last, mut released) = (0u32, 0u32, 0u32);
        for frame in 1..=120 {
            input.begin_frame();
            g.update(&input);
            if g.boulder_push.is_some() {
                if first == 0 {
                    first = frame;
                }
                last = frame;
            } else if first > 0 {
                released = frame;
                break;
            }
        }
        assert_eq!(first, 1, "the push owns the frame the collide resolved");
        assert_eq!(released, last + 1, "…and releases on the next frame");
        assert_eq!(
            last - first + 1,
            firered_data::movement::Speed::Slower.frames(),
            "it holds the boulder's whole slower walk ({first}..={last})"
        );
        assert!(
            last - first + 1 > PLAYER_WALK_IN_PLACE_FRAMES,
            "longer than the in-place beat: {first}..={last}"
        );
        assert!(g.movements.is_empty(), "the boulder has landed: {last}");

        // …and the pad is dead the whole way: take the free way mid-push and
        // the turn only comes on the frame the push releases it.
        let mut g = game_on("VictoryRoad_3F", 34, 18);
        g.set_flag("FLAG_SYS_USE_STRENGTH");
        g.actor.set_facing(Direction::Left); // as above: the walker faces west
        let mut turned_at = 0u32;
        let mut released_at = 0u32;
        for frame in 1..=120 {
            let mut input = InputState::new();
            input.press(if frame < 4 { GbButton::Left } else { away.1 });
            input.begin_frame();
            g.update(&input);
            if frame >= 3 && g.boulder_push.is_none() && released_at == 0 {
                released_at = frame;
            }
            if turned_at == 0 && g.actor.facing() == away.0 {
                turned_at = frame;
            }
        }
        assert!(released_at > 0, "the push finished");
        // The release lands in the same frame's *task* section, after the field
        // input has already been read (the ROM's `RunTasks` runs behind
        // `CB1_Overworld`, overworld.c:1397-1403), so the pad comes back one
        // frame later.
        assert_eq!(
            turned_at,
            released_at + 1,
            "the turn waited for the landing ({turned_at} vs {released_at})"
        );
        assert!(g.actor.tile() != (x, y), "and then walks the free way");

        // The lock is the *pad's*: a script's `applymovement LOCALID_PLAYER`
        // still drives the player through the object-event system (the ROM's
        // flag never reaches it), so a forced step mid-push moves.
        let mut g = game_on("VictoryRoad_3F", 34, 18);
        g.set_flag("FLAG_SYS_USE_STRENGTH");
        let mut input = InputState::new();
        input.press(GbButton::Left);
        for _ in 0..20 {
            input.begin_frame();
            g.update(&input);
        }
        assert!(g.boulder_push.is_some(), "still pushing");
        let held = g.actor.tile();
        g.movements.push(MovementTask::new(
            None,
            vec![
                firered_data::movement::Instruction::Walk {
                    dir: firered_data::movement::Dir::Down,
                    speed: firered_data::movement::Speed::Slower,
                },
                firered_data::movement::Instruction::StepEnd,
            ],
        ));
        idle_frames(&mut g, 40);
        assert_ne!(g.actor.tile(), held, "the forced walk is not the pad's");
    }

    /// A boulder is not a wall: `COLLISION_PUSHED_BOULDER` is one of the kinds
    /// `PlayerNotOnBikeMoving` keeps out of `PlayerNotOnBikeCollide`
    /// (src/field_player_avatar.c:495-505, decided by `TryPushBoulder` inside
    /// `CheckForObjectEventCollision`, :568-586), so a push that starts speaks
    /// `SE_M_STRENGTH` and wears `DoBoulderDust`'s own sixteen-frame in-place
    /// (:1432) — no wall cue, no slow bump pose. A boulder that cannot move
    /// (no STRENGTH) is a plain object event and bumps like any wall.
    #[test]
    fn a_boulder_bump_is_not_a_wall_bump() {
        // Victory Road 3F: a boulder at (33,18), the player just east of it.
        // Facing west first: the walker has walked up to it (a press that turns
        // would spend the turn beat first, M994).
        let mut g = game_on("VictoryRoad_3F", 34, 18);
        g.actor.set_facing(Direction::Left);
        let (idle, leg, other, _) = facing_frames(Direction::Left);
        g.sfx.clear();
        let mut input = InputState::new();
        input.press(GbButton::Left);
        let mut drawn: Vec<usize> = Vec::new();
        for _ in 0..32 {
            input.begin_frame();
            g.update(&input);
            drawn.push(g.player_frame().0);
        }
        assert!(
            g.boulder_push.is_none() && g.player_in_place.is_none(),
            "nothing pushed without STRENGTH"
        );
        assert_eq!(&drawn[0..16], &[leg; 16], "a plain object event still bumps");
        assert_eq!(&drawn[16..32], &[idle; 16], "…on the slow bump's still");
        assert!(
            g.sfx.recent().iter().any(|e| e.name == "SE_WALL_HIT"),
            "…and cues it"
        );

        // With STRENGTH the push owns the beat: `SE_M_STRENGTH` and
        // `DoBoulderDust`'s normal sixteen-frame in-place, and no wall cue on
        // the frame the push starts. Its in-place is `InitMoveInPlace`'s too,
        // so it wears the leg the rhythm is on: the wall bump just above put a
        // whole 32-frame beat in, and that beat's own still — the half
        // `SetStepAnimHandleAlternation` maps to the *other* leg — is what the
        // push's beat leads with (M998 §1).
        g.set_flag("FLAG_SYS_USE_STRENGTH");
        g.actor.set_facing(Direction::Left); // as above: the walker faces west
        g.sfx.clear();
        let mut input = InputState::new();
        input.press(GbButton::Left);
        let mut pushed_drawn: Vec<usize> = Vec::new();
        for _ in 0..20 {
            input.begin_frame();
            g.update(&input);
            pushed_drawn.push(g.player_frame().0);
        }
        assert!(g.boulder_push.is_some(), "the push is in flight");
        assert_eq!(&pushed_drawn[0..8], &[other; 8], "the push's own in-place");
        assert_eq!(&pushed_drawn[8..16], &[idle; 8], "…is the normal 8/8");
        assert!(
            !g.sfx.recent().iter().any(|e| e.name == "SE_WALL_HIT"),
            "a started push is not a wall bump"
        );
        assert!(
            g.sfx.recent().iter().any(|e| e.name == "SE_M_STRENGTH"),
            "it speaks SE_M_STRENGTH instead"
        );
    }

    #[test]
    fn the_battle_cries_on_sendout_and_faint() {
        // M529: `Task_PlayCryWhenReleasedFromBall` (src/pokeball.c:680-702)
        // cries for the released mon, and `playfaintcry`
        // (data/battle_scripts_1.s:2801-2812) cries again when it goes down —
        // both through the game's bus.
        let mut g = game_on("Route1", 10, 6);
        g.pending_encounter = Some(("PIDGEY".to_string(), 5));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        assert!(g.battle.is_some(), "the battle started");

        // The intro's message box drives the send-outs (the cry lands when
        // the ball opens, `FOE_BALL_OPEN`), so march through it and then look
        // at what the bus saw.
        g.sfx.clear();
        march_to_menu(&mut g);
        let cried = |name: &str| {
            g.sfx
                .recent()
                .iter()
                .find(|e| e.source == crate::sfx::SfxSource::Cry && e.name == name)
                .cloned()
                .unwrap_or_else(|| {
                    panic!(
                        "{name} cried: {:?}",
                        g.sfx.recent().iter().map(|e| (e.name.as_ref(), e.source.name())).collect::<Vec<_>>()
                    )
                })
        };
        let foe = cried("PIDGEY");
        assert_eq!(foe.cry_mode, Some("normal"), "a healthy mon cries NORMAL");
        assert_eq!(foe.pan, 25, "the foe side pans +25");
        assert_eq!(foe.id, firered_data::cries::cry("PIDGEY").unwrap().cry_id);
        let lead = cried("CHARMANDER");
        assert_eq!(lead.pan, -25, "the player's side pans -25");
        assert_eq!(lead.volume, 120, "CRY_VOLUME");

        // The faint: `PlayCry_ByMode(…, ±25, CRY_MODE_FAINT)`.
        g.sfx.clear();
        if let Some(b) = g.battle.as_mut() {
            b.debug_weaken_enemies(1);
        }
        g.party[0].moves[0] = ("SCRATCH".into(), 25);
        choose_move(&mut g, 0);
        finish_turn(&mut g);
        let faint = g
            .sfx
            .recent()
            .iter()
            .find(|e| e.source == crate::sfx::SfxSource::Cry && e.cry_mode == Some("faint"))
            .unwrap_or_else(|| {
                panic!(
                    "the fainting foe cries: {:?}",
                    g.sfx.recent().iter().map(|e| (e.name.as_ref(), e.cry_mode)).collect::<Vec<_>>()
                )
            });
        assert_eq!(faint.name, "PIDGEY");
        assert_eq!(faint.pan, 25, "the foe's faint cry pans +25");
    }

    #[test]
    fn the_bus_models_the_roms_player_gate() {
        // Two SE1 cues in a row where the second is quieter (priority 4 < 5):
        // `MPlayStart` drops it (src/m4a.c:611-666). The port's own hold comes
        // from the first cue's sequence length (se_bag_cursor is 4 frames).
        let mut g = game_on("PalletTown", 8, 9);
        g.sfx.clear();
        g.sfx.play(firered_data::sfx::SE_BAG_CURSOR);
        let dropped = g.sfx.play(firered_data::sfx::SE_BALL_BOUNCE_1);
        assert!(!dropped.started, "priority 4 on a busy priority-5 SE1");
        assert_eq!(
            g.sfx.names_on(dropped.frame),
            vec!["SE_BAG_CURSOR", "SE_BALL_BOUNCE_1"],
            "the dropped request is logged too"
        );
        assert!(g.sfx.started_on(dropped.frame) == vec!["SE_BAG_CURSOR"]);
    }

    // ── M588: the road to Pewter ───────────────────────────────────────

    /// M588：`trainerbattle_*` 的事件脚本。宏的第四个参数是"赢下这场之后脚本
    /// 去哪"（ROM 的 `gotobeatenscript` → `sTrainerABattleScriptRetAddr`，
    /// src/battle_setup.c:82/:125；`EventScript_EndTrainerBattleContinueScript`，
    /// data/scripts/trainer_battle.inc:117-127）。道馆主的徽章就在那块里立起来
    /// ——以前执行器当它不存在（赢了之后接着往下跑），于是 `FLAG_BADGE01_GET`
    /// 永远没人立，`set_gym_trainers` 也没人跑。
    #[test]
    fn a_won_trainer_battle_resumes_at_the_macros_event_script() {
        let mut g = brock_original_starting_party();
        brock_original_battle_and_reward(&mut g);
        assert!(g.has_flag("FLAG_BADGE01_GET"), "the badge flag");
        assert!(g.has_flag("FLAG_DEFEATED_BROCK"), "FLAG_DEFEATED_BROCK");
        assert_eq!(g.vars.get("VAR_MAP_SCENE_PEWTER_CITY"), 1);
        // `set_gym_trainers 1` rides the same block: CAMPER LIAM is marked
        // fought (`data/scripts/set_gym_trainers.inc:13-15`).
        assert!(
            g.defeated_trainers.iter().any(|t| t == "CAMPER_LIAM"),
            "the gym's own trainer flag: {:?}",
            g.defeated_trainers
        );
    }

    /// M588：只有 `trainerbattle_single` / `_double` **有**事件脚本这个参数。
    /// rematch 族末尾是"人数不够"的文本标签、earlyrival 末尾是旗标字，把它们
    /// 当成事件脚本会让脚本跳进一段文本（Route 12 那对年轻情侣的
    /// `trainerbattle_rematch_double` 正是这种——视觉 oracle 的 double_battle
    /// 场景一眼照出来）。
    #[test]
    fn only_the_forms_that_carry_an_event_script_report_one() {
        let args = ["TRAINER_X", "Intro", "Lose", "EventScript", "NO_MUSIC"];
        assert_eq!(
            FireRedGame::trainer_event_script("trainerbattle_single", &args),
            Some("EventScript".to_string())
        );
        assert_eq!(
            FireRedGame::trainer_event_script("trainerbattle_double", &args),
            Some("NO_MUSIC".to_string()),
            "the double form's fifth argument is the script"
        );
        assert_eq!(
            FireRedGame::trainer_event_script("trainerbattle_no_intro", &args),
            None
        );
        assert_eq!(
            FireRedGame::trainer_event_script("trainerbattle_rematch_double", &args),
            None,
            "the rematch form's fourth argument is a text label"
        );
        assert_eq!(
            FireRedGame::trainer_event_script("trainerbattle_earlyrival", &args),
            None
        );
        assert_eq!(
            FireRedGame::trainer_event_script("trainerbattle_single", &["T1", "I", "L"]),
            None,
            "the macro's default `FALSE` means no script"
        );
        assert_eq!(
            FireRedGame::trainer_event_script("trainerbattle_single", &["T1", "I", "L", "FALSE"]),
            None
        );
        // …and the object-side lookup agrees: Route 12's couple has no event
        // script even though the record carries a rematch block.
        assert_eq!(FireRedGame::object_event_script("Route12_EventScript_Gia"), None);
        assert_eq!(
            FireRedGame::object_event_script("PewterCity_Gym_EventScript_Brock"),
            Some("PewterCity_Gym_EventScript_DefeatedBrock".to_string())
        );
    }

    // ── M587: the map-entry batch ──────────────────────────────────────
    //
    // These commands all run from the scripts a map runs *as it loads*
    // (`OnTransition` / `OnResume` / `OnLoad`, and the warp-into-map table),
    // so the tests enter the map and look at the state the entry left behind
    // — not at the command on its own.

    /// `setworldmapflag` (`ScrCmd_setworldmapflag`, src/scrcmd.c:597-603 →
    /// `MapPreview_SetFlag`): a map's `OnTransition` marks itself on the region
    /// map. The write lands *after* the temp block the same load just wiped
    /// (a world-map flag is a save-block flag), and walking back in is a
    /// second, idempotent write.
    #[test]
    fn entering_a_map_marks_it_on_the_region_map() {
        let mut g = game_on("CeladonCity", 20, 20);
        assert_ne!(g.flags.get("FLAG_WORLD_MAP_CELADON_CITY"), Some(true));
        g.enter_map("CeladonCity", 20, 20);
        assert_eq!(
            g.flags.get("FLAG_WORLD_MAP_CELADON_CITY"),
            Some(true),
            "CeladonCity_OnTransition's setworldmapflag"
        );
        g.enter_map("CeladonCity", 20, 21);
        assert_eq!(g.flags.get("FLAG_WORLD_MAP_CELADON_CITY"), Some(true));
        assert_eq!(g.map.name(), "CeladonCity");
    }

    /// `setrespawn` (`:2074-2080` → `SetLastHealLocationWarp`) end to end:
    /// the Pokémon Center's own `OnTransition` arms it, and the next whiteout
    /// wakes the player up at the tile `SetWhiteoutRespawnWarpAndHealerNpc`
    /// gives that centre (src/heal_location.c:80-120 — (7, 4) unless the map
    /// is one of the four with its own).
    #[test]
    fn the_center_you_last_walked_into_is_where_a_whiteout_wakes_you() {
        let mut g = game_on("CeladonCity", 20, 20);
        g.enter_map("CeladonCity_PokemonCenter_1F", 4, 8);
        assert_eq!(
            g.last_heal,
            Some(("CeladonCity_PokemonCenter_1F".to_string(), 7, 4)),
            "the centre's OnTransition wrote the respawn point"
        );
        g.money = 3000;
        whiteout_now(&mut g);
        assert_eq!(g.whiteouts, 1, "the whiteout is counted (M589)");
        assert_eq!(g.map.name(), "CeladonCity_PokemonCenter_1F");
        assert_eq!(g.actor.tile(), (7, 4), "the ROM's tile for the centre");
        assert!(g.money < 3000, "the whiteout cost money");
        assert!(g.party.iter().all(|m| m.hp > 0), "the party was healed");

        // The four centres with a tile of their own: Indigo Plateau's is
        // (13, 12) (`sWhiteoutRespawnHealCenterMapIdxs`).
        let mut g = game_on("IndigoPlateau_PokemonCenter_1F", 12, 6);
        g.enter_map("IndigoPlateau_PokemonCenter_1F", 12, 6);
        assert_eq!(
            g.last_heal,
            Some(("IndigoPlateau_PokemonCenter_1F".to_string(), 13, 12))
        );
    }

    /// `setobjectxyperm` + `setobjectmovementtype` write the object's
    /// *template*, and the spawn that follows the map's `OnTransition` reads
    /// the rewritten row — Cinnabar Island's ferry branch
    /// (`VAR_MAP_SCENE_CINNABAR_ISLAND_2 == 1`) is one `OnTransition` that
    /// moves BILL to the dock and turns him west, and `savebgm` rides along.
    /// The template copy is re-loaded from the map header on every load
    /// (`LoadObjEventTemplatesFromHeader`, src/overworld.c:405-436), so the
    /// map's own script is what re-applies it — the next visit with the
    /// variable reading 0 is back to the header's row.
    #[test]
    fn a_map_script_pins_an_object_and_saves_the_bgm() {
        let mut g = game_on("CinnabarIsland", 20, 7);
        g.vars.set("VAR_MAP_SCENE_CINNABAR_ISLAND_2", 1);
        g.enter_map("CinnabarIsland", 20, 7);
        let bill = |g: &FireRedGame| {
            g.npcs
                .iter()
                .find(|n| n.local_id.as_deref() == Some("LOCALID_CINNABAR_BILL"))
                .map(|n| (n.tile(), n.facing, n.movement))
                .expect("BILL is on Cinnabar Island")
        };
        assert_eq!(
            bill(&g),
            ((15, 12), Direction::Left, NpcMovement::Fixed),
            "`setobjectxyperm` + `setobjectmovementtype … MOVEMENT_TYPE_FACE_LEFT`"
        );
        assert_eq!(
            g.saved_bgm,
            firered_data::sfx::id_of("MUS_FOLLOW_ME"),
            "`savebgm MUS_FOLLOW_ME`"
        );

        // The ferry's own trick: the field comes back to the saved song
        // (`Overworld_PlaySpecialMapMusic`), which is how MUS_FOLLOW_ME
        // survives the walk out of the Pokémon Center.
        g.sfx.clear();
        g.play_special_map_music();
        assert_eq!(g.sfx.current_bgm(),firered_data::sfx::id_of("MUS_FOLLOW_ME"));
        assert!(g.sfx.recent().is_empty(),"the already selected saved music is not restarted");

        let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut continued = game_on("Route1", 12, 6);
        continued.load_save(&saved);
        assert_eq!(continued.saved_bgm, firered_data::sfx::id_of("MUS_FOLLOW_ME"));
        assert_eq!(continued.sfx.current_bgm(), firered_data::sfx::id_of("MUS_FOLLOW_ME"),
            "Continue plays SaveBlock1.savedMusic");
        assert_eq!(bill(&continued), bill(&g), "saved templates also retain Bill's position");

        // Wandering off and back with the variable cleared: the header's own
        // row stands again, and the saved song went with the map load.
        g.vars.set("VAR_MAP_SCENE_CINNABAR_ISLAND_2", 0);
        g.enter_map("CeladonCity", 20, 20);
        g.enter_map("CinnabarIsland", 20, 7);
        assert_eq!(
            bill(&g),
            ((20, 7), Direction::Right, NpcMovement::Fixed),
            "the header's own row"
        );
        assert_eq!(g.saved_bgm, None, "`Overworld_ClearSavedMusic` on the load");
    }

    /// `turnobject` (`:1153-1160` → `ObjectEventTurnByLocalIdAndMap`) on
    /// `LOCALID_PLAYER`: Resort Gorgeous' warp table turns the player north
    /// while `VAR_MAP_SCENE_FIVE_ISLAND_RESORT_GORGEOUS` reads 1.
    #[test]
    fn a_warp_script_can_turn_the_player() {
        let mut g = game_on("FiveIsland_ResortGorgeous", 30, 20);
        g.vars.set("VAR_MAP_SCENE_FIVE_ISLAND_RESORT_GORGEOUS", 1);
        g.enter_map("FiveIsland_ResortGorgeous", 30, 20);
        assert_eq!(g.actor.facing(), Direction::Up, "`turnobject … DIR_NORTH`");
        let mut g = game_on("FiveIsland_ResortGorgeous", 30, 20);
        g.vars.set("VAR_MAP_SCENE_FIVE_ISLAND_RESORT_GORGEOUS", 0);
        g.enter_map("FiveIsland_ResortGorgeous", 30, 20);
        assert_eq!(g.actor.facing(), Direction::Down, "the table's other branch");
    }

    /// `setweather` (`:685-691` → `SetSavedWeather`) and `doweather`
    /// (`:699-703` → `DoCurrentWeather`): each Tanoby chamber darkens itself
    /// on the way in (`EventScript_TryDarkenRuins`, WEATHER_SHADE = 11) until
    /// `FLAG_SYS_UNLOCKED_TANOBY_RUINS` is up.
    #[test]
    fn scripted_chamber_weather_drives_rendering_fade_and_save() {
        let mut g = game_on("SevenIsland_TanobyRuins_LiptooChamber", 10, 10);
        g.enter_map("SevenIsland_TanobyRuins_LiptooChamber", 10, 10);
        assert_eq!(g.field_weather, 11);
        assert_eq!(g.field_gamma_index(), 3, "script WEATHER_SHADE must affect field colours");
        let saved: serde_json::Value = serde_json::from_str(&g.to_save().to_json()).unwrap();
        assert_eq!(saved["saved_weather"], 11, "SaveBlock1 weather survives CONTINUE");
        let mut forest = game_on("ViridianForest", 10, 10);
        assert_eq!(forest.field_weather, 11, "initial current weather comes from map header");
        forest.enter_map("PalletTown", 10, 10);
        assert_eq!(forest.saved_weather, Some(2), "a fresh map load replaces the previous map's weather");
        assert_eq!(forest.field_gamma_index(), 0);
    }

    #[test]
    fn scripted_chamber_background_uses_original_weather_palette() {
        let mut g=game_on("SevenIsland_TanobyRuins_LiptooChamber",11,15);
        g.enter_map("SevenIsland_TanobyRuins_LiptooChamber",11,15);
        let tile=g.map.metatile(GameMap::block_metatile_id(g.map.block_at(11,13))).unwrap();
        let expected=include_bytes!("../../../../../assets/weather/liptoo-faded.gbapal");
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
        g.draw_half(&mut fb,&g.map,&tile.entries,0,0,0);
        let mut checked=0;
        for q in 0..4 {
            let e=TileEntry::decode(tile.entries[q]);let pixels=g.map.tile(e.tile).unwrap();
            for y in 0..8 {for x in 0..8 {
                let ci=pixels[(if e.vflip {7-y}else{y})*8+if e.hflip {7-x}else{x}];
                if ci==0 {continue;}
                let off=(usize::from(e.pal)*16+usize::from(ci))*2;
                let word=u16::from_le_bytes([expected[off],expected[off+1]]);
                let expand=|shift:u32|{let v=((word>>shift)&31u16) as u8;(v<<3)|(v>>2)};
                let actual=fb.get_pixel((q%2*8+x) as u32,(q/2*8+y) as u32).unwrap();
                assert_eq!([actual.r,actual.g,actual.b],[expand(0),expand(5),expand(10)]);
                checked+=1;
            }}
        }
        assert!(checked>100);
        let mut fade=crate::fade::WeatherFadeIn::for_weather(crate::field_weather::weather_name(g.field_weather)).unwrap();
        for coeff in (1..=16).rev() {assert_eq!(fade.tick(),coeff); }
        assert_eq!(fade.tick(),0);
        assert!(!fade.active(),"script shade uses original 16-call incoming fade");
    }

    #[test]
    fn scripted_weather_continue_retains_override_and_legacy_uses_header() {
        for map in GameMap::available().into_iter().filter(|n| n.starts_with("SevenIsland_TanobyRuins_") && n.ends_with("Chamber")) {
            let mut g=game_on(map,5,5);g.enter_map(map,5,5);
            assert_eq!(g.field_gamma_index(),3,"{map} locked chamber shade");
            let s=g.to_save();assert_eq!(s.saved_weather,Some(11));
            let s=SaveState::from_json(&s.to_json()).unwrap();
            let mut restored=game_on("PalletTown",10,10);restored.load_save(&s);
            assert_eq!(restored.field_weather,11,"{map} Continue");
            assert_eq!(restored.field_gamma_index(),3);
            g.set_flag("FLAG_SYS_UNLOCKED_TANOBY_RUINS");g.enter_map(map,5,5);
            assert_eq!(g.field_gamma_index(),0,"{map} unlocked chamber");
        }
        let g=game_on("ViridianForest",29,62);
        let mut json:serde_json::Value=serde_json::from_str(&g.to_save().to_json()).unwrap();
        json.as_object_mut().unwrap().remove("saved_weather");
        let old=SaveState::from_json(&json.to_string()).unwrap();
        assert_eq!(old.saved_weather,None);
        let mut restored=game_on("PalletTown",10,10);restored.load_save(&old);
        assert_eq!(restored.field_weather,11);
        assert_eq!(restored.field_gamma_index(),3);
    }

    #[test]
    fn scripted_weather_positive_gamma_changes_on_twenty_frame_callbacks() {
        let mut g=game_on("SevenIsland_TanobyRuins_LiptooChamber",5,5);
        assert!(g.run_map_script_now("SevenIsland_TanobyRuins_LiptooChamber","on_transition"));
        assert_eq!(g.field_gamma_index(),0,"a script change starts without an instant palette jump");
        let mut input=InputState::new();
        for frame in 1..=60 {
            g.update(&input);input.begin_frame();
            assert_eq!(g.field_gamma_index(),frame/20,"original gammaStepDelay20 callback {frame}");
        }
    }

    #[test]
    fn a_chamber_script_sets_the_weather_it_asks_for() {
        let mut g = game_on("SevenIsland_TanobyRuins_LiptooChamber", 10, 10);
        assert_eq!(g.field_weather, 0, "the map header's own weather");
        g.enter_map("SevenIsland_TanobyRuins_LiptooChamber", 10, 10);
        assert_eq!(g.saved_weather, Some(11), "`setweather WEATHER_SHADE`");
        assert_eq!(g.field_weather, 11, "`doweather` started it");
        let mut g = game_on("SevenIsland_TanobyRuins_LiptooChamber", 10, 10);
        g.set_flag("FLAG_SYS_UNLOCKED_TANOBY_RUINS");
        g.enter_map("SevenIsland_TanobyRuins_LiptooChamber", 10, 10);
        assert_eq!(g.saved_weather, Some(0), "the unlocked branch retains header weather");
        assert_eq!(g.field_weather, 0);
    }

    /// `special DoPokemonLeagueLightingEffect` (src/field_specials.c:
    /// 2133-2158) from the champion's room `OnResume`: the room arms the
    /// task with *its* timer table, the task steps the palette index every
    /// timer frames — and stands still while the room's own entry flag
    /// (`FLAG_TEMP_2`) is down, exactly the ROM's guard. The Elite Four
    /// rooms' own `OnResume` label takes their table; the cancel branch
    /// (`FLAG_TEMP_3`) ends once the room's `FLAG_TEMP_4` says so.
    #[test]
    fn the_league_rooms_arm_their_lighting_task() {
        let mut g = game_on("PokemonLeague_ChampionsRoom", 12, 5);
        // M1067: the room's own entry scene is armed whenever `VAR_TEMP_1` is 0
        // (the temp block is wiped by every load), and this test wants the
        // *lighting* task, not the walk-in.  `..._OnResume`'s own
        // `StopSceneTrigger` is the ROM's own guard: a room whose champion is
        // already down does not play the scene again, and a beaten champion is
        // what this fixture pins — the same documented-fixture style as the
        // `VAR_MAP_SCENE_POKEMON_LEAGUE` write the Elite Four rooms below use.
        g.defeated_trainers.push("CHAMPION_FIRST_CHARMANDER".into());
        g.enter_map("PokemonLeague_ChampionsRoom", 12, 5);
        assert_eq!(
            g.league_lighting,
            Some(LeagueLighting::Running {
                champion_room: true,
                timer: 20,
                step: 0
            }),
            "the champion's room's first step lasts 20 frames"
        );
        // The flag ``Task_RunPokemonLeagueLightingEffect`` waits on: without
        // it the timer does not spend itself.
        idle_frames(&mut g, 25);
        assert_eq!(
            g.league_lighting,
            Some(LeagueLighting::Running {
                champion_room: true,
                timer: 20,
                step: 0
            }),
            "FLAG_TEMP_2 down: the task stands still"
        );
        g.set_flag("FLAG_TEMP_2");
        idle_frames(&mut g, 20);
        assert_eq!(
            g.league_lighting,
            Some(LeagueLighting::Running {
                champion_room: true,
                timer: 8,
                step: 1
            }),
            "the champion's room cycles every 8 frames"
        );
        idle_frames(&mut g, 56);
        assert_eq!(
            g.league_lighting,
            Some(LeagueLighting::Running {
                champion_room: true,
                timer: 20,
                step: 0
            }),
            "7 steps later the cycle is back at the start"
        );

        // The Elite Four rooms' table (40 frames, then 12 apiece): their own
        // `OnResume` label, run from data since M1065 (`..._OnResume` →
        // `special DoPokemonLeagueLightingEffect` with `VAR_0x8004` naming the
        // room).  The room is entered with its own entry scene already behind
        // it (`VAR_MAP_SCENE_POKEMON_LEAGUE == 1`), so the walk-in row stands
        // down and the map load's own tags are what arms the task.
        assert!(FireRedGame::map_script_wired(
            "PokemonLeague_LoreleisRoom",
            "on_resume"
        ));
        let mut g = game_on("PokemonLeague_LoreleisRoom", 12, 5);
        g.vars.set("VAR_MAP_SCENE_POKEMON_LEAGUE", 1);
        g.enter_map("PokemonLeague_LoreleisRoom", 12, 5);
        assert_eq!(
            g.league_lighting,
            Some(LeagueLighting::Running {
                champion_room: false,
                timer: 40,
                step: 0
            })
        );

        // FLAG_TEMP_3 (the room's battle is under way) takes the cancel
        // branch; the task ends when FLAG_TEMP_4 (the door) is up.
        let mut g = game_on("PokemonLeague_ChampionsRoom", 12, 5);
        g.set_flag("FLAG_TEMP_3");
        assert!(g.run_map_script_now("PokemonLeague_ChampionsRoom", "on_resume"));
        assert_eq!(
            g.league_lighting,
            Some(LeagueLighting::Cancelling { champion_room: true })
        );
        idle_frames(&mut g, 2);
        assert_eq!(
            g.league_lighting,
            Some(LeagueLighting::Cancelling { champion_room: true }),
            "still waiting for FLAG_TEMP_4"
        );
        g.set_flag("FLAG_TEMP_4");
        idle_frames(&mut g, 2);
        assert!(g.league_lighting.is_none(), "the cancel task ended");
    }

    /// `special StartOldManTutorialBattle` (src/battle_setup.c:301-308): the
    /// lesson is a WEEDLE L5 wild battle (`CreateMaleMon(&gEnemyParty[0],
    /// SPECIES_WEEDLE, 5)`), and the script's `waitstate` picks the rest of
    /// the scene back up when it is over — the reward and the map-scene
    /// variable land only then. The run is the map's own trigger
    /// (`ViridianCity_EventScript_TutorialTriggerLeft` — the old man walks
    /// over, the two face each other, then the battle).
    #[test]
    fn player_gender_saved_context_reaches_wild_trainer_and_double_battles() {
        for female in [false,true] {
            let mut original=game_on("Route1",10,6);original.player_female=female;original.player_name="RED".into();
            let save=original.to_save();let mut g=game_on("Route1",10,6);g.load_save(&save);
            g.start_wild_battle("PIDGEY",3);
            assert_eq!(g.battle.as_ref().unwrap().player_female,female);assert_eq!(g.battle.as_ref().unwrap().player_name,"RED");
            g.battle=None;g.start_trainer_battle("BUG_CATCHER_RICK");assert_eq!(g.battle.as_ref().unwrap().player_female,female);
            g.battle=None;g.party.push(firered_data::Mon::new(&g.pokedex,"ODDISH",20,&["ABSORB"]));
            g.start_trainer_battle("YOUNG_COUPLE_GIA_JES");assert_eq!(g.double_battle.as_ref().unwrap().player_female,female);
        }
    }

    #[test]
    fn the_old_man_starts_his_tutorial_battle() {
        let mut g = game_on("ViridianCity", 20, 12);
        let party_before=serde_json::to_value(&g.party).unwrap();
        let bag_before=g.bag.clone();
        let seen_before=g.dex_seen.clone(); let caught_before=g.dex_caught.clone();
        g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: "ViridianCity_EventScript_TutorialTriggerLeft".to_string(),
            owner: None,
            frames: vec![("ViridianCity_EventScript_TutorialTriggerLeft".to_string(), 0)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        });
        field029_drive_until(&mut g, "old man tutorial introduction", |g|g.battle.is_some());
        let b = g.battle.as_ref().expect("the tutorial battle opened");
        assert_eq!(b.enemy.species, "WEEDLE");
        assert_eq!(b.enemy.level, 5);
        assert!(g.tutorial_battle, "BATTLE_TYPE_OLD_MAN_TUTORIAL");
        assert_eq!(g.vars.get("VAR_MAP_SCENE_VIRIDIAN_CITY_OLD_MAN"), 0);

        // The battle over: the script runs on to the teachy TV.
        run_battle_to_completion(&mut g);
        assert!(!g.tutorial_battle, "the type flag goes with the battle");
        assert_eq!(g.battle_outcome,7);
        assert_eq!(serde_json::to_value(&g.party).unwrap(),party_before);
        assert_eq!(g.bag,bag_before,"the teaching bag restores before the later item reward");
        assert_eq!(g.dex_seen,seen_before); assert_eq!(g.dex_caught,caught_before);
        // The reward is the item std script's own scene by now (M745): the
        // fanfare's wait is a delay, so driving it needs frames as well as
        // presses.
        let _ = drive_scene_pressing(&mut g, 4000);
        assert!(g.script_run.is_none(), "the script ran to its end");
        assert_eq!(g.vars.get("VAR_MAP_SCENE_VIRIDIAN_CITY_OLD_MAN"), 2);
        assert_eq!(g.bag.count("TEACHY_TV"), 1, "the lesson's own reward");
        assert!(!g.script_lock);
    }

    #[test]
    fn old_man_tutorial_male_creation_matches_original_c_selection_and_packed_ivs() {
        let mut g=game_on("ViridianCity",20,7);
        for line in include_str!("../../../tests/fixtures/old_man_male_original.csv").lines() {
            let row:Vec<u32>=line.split(',').map(|n|n.parse().unwrap()).collect();
            g.rng=EncounterRng::from_native_state(row[0]);
            let m=g.create_old_man_tutorial_mon();
            assert_eq!((g.rng.state(),g.rng.calls()),(row[1],row[2] as u64));
            assert_eq!((m.ot_id,m.personality),(row[3],row[4]));
            assert_eq!(m.gender(),firered_data::pokedex::Gender::Male);
            let (a,b)=(row[5],row[6]);
            assert_eq!(m.ivs,[(a&31) as u8,((a>>5)&31) as u8,((a>>10)&31) as u8,(b&31) as u8,((b>>5)&31) as u8,((b>>10)&31) as u8]);
            assert_eq!((m.species.as_str(),m.level),("WEEDLE",5));
        }
    }

    /// `special EnterColosseumPlayerSpot` (src/cable_club.c:964-972): the
    /// spot's script hands the frame to the cable-club battle setup, which
    /// this port has no link to run. Like `CloseLink`, the special is a
    /// no-op: the script still runs to its `end` and nothing moves.
    #[test]
    fn the_colosseum_spot_special_is_a_no_op() {
        let mut g = game_on("BattleColosseum_2P", 8, 8);
        let before = (
            g.map.name().to_string(),
            g.actor.tile(),
            g.party.len(),
            g.money,
            g.npcs.len(),
        );
        g.vars.set("VAR_0x8005", 9);
        g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: "BattleColosseum_2P_EventScript_PlayerSpot0".to_string(),
            owner: None,
            frames: vec![(
                "BattleColosseum_2P_EventScript_PlayerSpot0".to_string(),
                0,
            )],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        });
        idle_frames(&mut g, 8);
        assert!(g.script_run.is_none(), "the script ran to its end");
        assert_eq!(g.vars.get("VAR_0x8005"), 0, "the spot's own `setvar`");
        assert_eq!(
            (
                g.map.name().to_string(),
                g.actor.tile(),
                g.party.len(),
                g.money,
                g.npcs.len(),
            ),
            before,
            "nothing about the world moved"
        );
    }
