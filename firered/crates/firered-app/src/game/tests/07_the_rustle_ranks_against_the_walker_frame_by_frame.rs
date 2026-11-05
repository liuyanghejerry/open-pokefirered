
    /// M997 的名次模型逐帧钉住：三个单帧 tap（内容帧 0 南下一步、17 垂向 beat、
    /// 26 再向西一步）里每个晃动相对玩家的名次。期望值来自真机实测
    /// （`docs/regression-m997` §1：把 ROM 的 `subpriority` 与精灵 OAM y 逐帧读出来
    /// 反推的判定，42 帧 × 两个晃动**零分歧**），所以这条测试就是那份校对的复现。
    #[test]
    fn the_rustle_ranks_against_the_walker_frame_by_frame() {
        let mut g = game_on("Route1", 12, 7);
        g.actor.set_facing(Direction::Down);
        // 换图落在草上会给玩家一格出生版晃动（端口 `enter_map` 的钩子，M995）；
        // 真机那边这一格是上一段走路留下的步进版，两边都停在图 0。
        g.spawn_grass_rustle(12, 7, (12, 7), RustleOwner::Player, true);
        let taps: [(u32, GbButton); 3] =
            [(0, GbButton::Down), (17, GbButton::Left), (26, GbButton::Left)];
        for c in 0..43u32 {
            let mut input = InputState::new();
            if let Some((_, b)) = taps.iter().find(|(f, _)| *f == c) {
                input.press(*b);
            }
            input.begin_frame();
            g.update(&input);
            let front = |tx: i32, ty: i32| -> Option<bool> {
                g.grass_rustles
                    .iter()
                    .find(|r| (r.tx, r.ty) == (tx, ty))
                    .map(|r| g.rustle_in_front_of_the_player(r))
            };
            // 走开那一格（这里是出生版）：名次一直在人身后——头十一帧吃第一条
            // 命令的 `+4`，之后是人已经站到下面一行、名次比它小的基准名次。
            // 寿命按原作：人这一步**落地**时 `ShiftStillObjectEventCoords` 把
            // `previousCoords` 收成 `currentCoords`（M1001 §1.3，M1002 把这一半
            // 挪到走路人的移动之后，落地那一帧本身就对上了），这一格就不再是
            // "刚走开的那一格"，`data[7]` 置起、精灵下一帧就停——所以它只活到
            // 内容帧 15（南下一步落地的那一帧）。
            assert_eq!(
                front(12, 7),
                if c <= 15 { Some(false) } else { None },
                "content {c}: the rustle on the tile being left"
            );
            assert_eq!(
                front(12, 8),
                Some(c >= 11),
                "content {c}: the rustle on the tile being entered (its first                  command's +4 keeps it behind the walker through content 10 — the                  counter's drain frame, which the sprite callback still reads as                  `animCmdIndex == 0`, M1002)"
            );
            if c >= 26 {
                assert_eq!(
                    front(11, 8),
                    Some(c >= 37),
                    "content {c}: the westward step's rustle (its first command                      carries the ROM's own +4)"
                );
            }
        }
    }

    /// 绘制顺序（M997 修正）：`UpdateGrassFieldEffectSubpriority`
    /// （src/field_effect_helpers.c:1390-1421）第二段遍历的结果是**草顶在走路人
    /// 身前**。ROM 的排序是 `SortSprites`（src/sprite.c:363-437）把
    /// `(oam.priority, subpriority)` **最小**的放最前（OAM 下标最小 = 画在最上），
    /// 而晃动的 `SetObjectSubpriorityByElevation(…, 0/4)` 与走路人的 `(…, 1)`
    /// 在同一格上时同排（`sElevationToSubpriority` 抵消），0 < 1 ⇒ 晃动本来就在
    /// 走路人前面——玩家踩在自己刚晃起来的那格草上时，草叶盖在人腿上
    /// （docs/regression-m996 §2 的逐像素证据：差异像素全是"ROM 是草叶色、端口
    /// 不是"，修前 40 帧里最大 106 px）。
    #[test]
    fn the_rustle_is_drawn_over_the_walker_standing_in_it() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("Route1", 10, 11);
        g.actor.set_facing(Direction::Up);
        let mut input = InputState::new();
        input.press(GbButton::Up);
        input.begin_frame();
        g.update(&input); // the step into (10,10) begins
        assert_eq!(g.grass_rustles.len(), 1);
        pump_frames(&mut g, STEP - 1); // finish the step; the player stands on it
        assert_eq!(g.actor.tile(), (10, 10));
        pump_frames(&mut g, 8); // the camera settles; the effects' lead is zero now
        // 站立在那一格上：`var > yhi` 不成立（`walker.py == rx`），所以没有"顶"
        // 这一说，名次由基准值决定 —— 晃动 0 < 走路人 1，晃动在前。
        assert!(
            g.rustle_in_front_of_the_player(&g.grass_rustles[0]),
            "the rustle outranks the walker standing on its own tile"
        );
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        let px = |x: u32, y: u32| fb.get_pixel(x, y).map(|c| (c.r, c.g, c.b));
        // 玩家的精灵框（16x32）与晃动的框（一格 16x16）在同一个相机坐标下：
        // 玩家左上 = 脚格像素 - 相机 - 一格，晃动左上 = 格子*16 - 相机。
        let (cam_x, cam_y) = (g.camera.position.x.round() as i32, g.camera.position.y.round() as i32);
        let (fx, fy) = (cam_x, cam_y);
        let p0 = (
            g.actor.px().round() as i32 - cam_x,
            g.actor.py().round() as i32 - cam_y - MT,
        );
        let r0 = (
            g.grass_rustles[0].tx * MT - fx,
            g.grass_rustles[0].ty * MT - fy,
        );
        assert_eq!(
            (r0.0 - p0.0, r0.1 - p0.1),
            (0, MT),
            "the rustle's box is the tile's box — the walker's sprite sits one tile above it"
        );
        let pal = firered_data::field_effects_gen::TALL_GRASS_PALETTE;
        let gfx = firered_data::field_effects_gen::TALL_GRASS_GFX;
        let picture = FireRedGame::grass_rustle_picture(&g.grass_rustles[0]);
        // 画面上那一格的颜色，`None` = 这张图上这一点是透明的。
        let want = |gx: i32, gy: i32| -> Option<(u8, u8, u8)> {
            let o = picture * GRASS_RUSTLE_FRAME_BYTES + (gy as usize * 16 + gx as usize) / 2;
            let b = gfx[o];
            let v = if gx % 2 == 0 { b >> 4 } else { b & 0xF };
            (v != 0).then(|| (pal[v as usize][0], pal[v as usize][1], pal[v as usize][2]))
        };
        // 走路人站在晃动的格子上：不透明的地方**草叶**赢（原作 0 < 1 的名次），
        // 草叶透明的地方露出走路人。
        let (frame, hflip) = g.player_frame();
        let (mut over, mut under) = (0, 0);
        for gy in 0..16i32 {
            for gx in 0..16i32 {
                let Some(c) = want(gx, gy) else { continue };
                let fy = gy as usize + MT as usize;
                let src_fx = if hflip { PLAYER_FRAME_W - 1 - gx as usize } else { gx as usize };
                let p = g.player.pixel(frame, src_fx, fy);
                let screen = ((r0.0 + gx) as u32, (r0.1 + gy) as u32);
                assert_eq!(
                    px(screen.0, screen.1),
                    Some(c),
                    "the rustle's own pixels are the ones on screen ({screen:?}; \
                     the walker's sprite wants {:?} there)",
                    (p.r, p.g, p.b)
                );
                if p.a == 0 {
                    under += 1;
                } else {
                    over += 1;
                }
            }
        }
        assert!(over > 0, "the blades are drawn over the walker's sprite");
        assert!(under > 0, "…and the walker shows where the blades are transparent");
    }

    /// 反过来的一支：走路人站在晃动那格的**南边**（`var > yhi` 成立）时，原作会
    /// 把晃动顶到 `linkedSprite->subpriority + 2`——也就是**画在他身后**。
    /// 这一支是玩家踩在草上、草在上一格的情形，人必须在草前面。
    #[test]
    fn the_rustle_goes_behind_a_walker_standing_below_it() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("Route1", 10, 11);
        g.actor.set_facing(Direction::Up);
        let mut input = InputState::new();
        input.press(GbButton::Up);
        input.begin_frame();
        g.update(&input); // the step into (10,10) begins
        assert_eq!(g.grass_rustles.len(), 1);
        pump_frames(&mut g, STEP - 1);
        assert_eq!(g.actor.tile(), (10, 10));
        pump_frames(&mut g, 8); // …and let the camera settle (M997's effects lead)
        // 站在那一格上时草在前（`var > yhi` 不成立）……
        let cam_y = g.camera.position.y.round() as i32;
        assert!(
            g.rustle_in_front_of_the_player(&g.grass_rustles[0]),
            "standing on the tile: the base rank puts the rustle in front"
        );
        // 换一名 NPC 来当这只晃动的主人（同一格、同一个精灵）：M1001 的寿命口径
        // 下，玩家**自己落地**就把 (10,10) 当成"离开"了（`ShiftStillObjectEvent
        // Coords`），而这一支要比的是他站在它南边一格时的那条规则。`frame` 直接
        // 推到第一条命令之后，名次就是基准值（不带 `+4`）。
        let npc = g
            .npcs
            .iter()
            .position(|n| !n.hidden)
            .expect("an NPC to own the rustle");
        g.clear_grass_rustles();
        g.spawn_grass_rustle(10, 10, (10, 10), RustleOwner::Npc(npc), false);
        for _ in 0..11 { g.tick_grass_rustles(); }
        // ……往南走一步就落到它下面（`walker.py = 11*16 > 10*16 = ry`），
        // `x` 也还在晃动的跨度里 ⇒ 原作那一顶成立，晃动排到人身前。
        step(&mut g, GbButton::Down, STEP); // 先付转向 beat，再走一格
        pump_frames(&mut g, 8); // the camera settles (the effects' one-frame lead goes to 0)
        let cam_y = g.camera.position.y.round() as i32;
        let px = g.actor.px().round() as i32;
        let py = g.actor.py().round() as i32;
        assert_eq!(g.actor.tile(), (10, 11));
        assert!(
            FireRedGame::walker_hands_rustle_to(&g.grass_rustles[0], px, py),
            "standing a row below: the walker takes the rustle (rom f1398-1420)"
        );
        assert!(
            !g.rustle_in_front_of_the_player(&g.grass_rustles[0]),
            "…so the ROM's lift puts the rustle behind the walker"
        );
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        // 人现在在草下一格：他的精灵框（16x32）上缘正好压在晃动那一格上，
        // 也就是晃动的整块框都落在他精灵的上半身里 —— 比一比就能看出名次：
        // 两边都不透明的地方**人赢**（原作把他顶到晃动前面），草叶透明的地方
        // 露出走路人，人透明的地方露出草叶。
        let (cam_x, cam_y) = (g.camera.position.x.round() as i32, g.camera.position.y.round() as i32);
        let (fx, fy) = (cam_x, cam_y);
        let r0 = (
            g.grass_rustles[0].tx * MT - fx,
            g.grass_rustles[0].ty * MT - fy,
        );
        let p0 = (
            g.actor.px().round() as i32 - cam_x,
            g.actor.py().round() as i32 - cam_y - MT,
        );
        assert_eq!(
            r0.1 - p0.1,
            0,
            "the rustle's box is the top half of the walker's 16x32 sprite now"
        );
        let pal = firered_data::field_effects_gen::TALL_GRASS_PALETTE;
        let gfx = firered_data::field_effects_gen::TALL_GRASS_GFX;
        let picture = FireRedGame::grass_rustle_picture(&g.grass_rustles[0]);
        let blade = |gx: i32, gy: i32| -> Option<(u8, u8, u8)> {
            let o = picture * GRASS_RUSTLE_FRAME_BYTES + (gy as usize * 16 + gx as usize) / 2;
            let b = gfx[o];
            let v = if gx % 2 == 0 { b >> 4 } else { b & 0xF };
            (v != 0).then(|| (pal[v as usize][0], pal[v as usize][1], pal[v as usize][2]))
        };
        let (frame, hflip) = g.player_frame();
        let (mut over, mut under, mut walker_shows) = (0, 0, 0);
        for gy in 0..16i32 {
            for gx in 0..16i32 {
                let screen = ((r0.0 + gx) as u32, (r0.1 + gy) as u32);
                let got = fb.get_pixel(screen.0, screen.1).map(|c| (c.r, c.g, c.b));
                let src_fx = if hflip { PLAYER_FRAME_W - 1 - gx as usize } else { gx as usize };
                let p = g.player.pixel(frame, src_fx, gy as usize);
                match (blade(gx, gy), p.a) {
                    (Some(c), 0) => {
                        assert_eq!(got, Some(c), "the blade shows ({screen:?})");
                        under += 1;
                    }
                    (Some(_), _) => {
                        assert_eq!(
                            got,
                            Some((p.r, p.g, p.b)),
                            "the walker is drawn over the blade ({screen:?})"
                        );
                        over += 1;
                    }
                    (None, _) => walker_shows += 1,
                }
            }
        }
        assert!(over > 0, "the walker wins where they are both opaque");
        assert!(under + walker_shows > 0, "…and the rest is untouched");
    }

    /// `offset = animCmdIndex == 0 ? 4 : 0` 那一半（src/field_effect_helpers.c:
    /// 320-332）：只有动画的**第一条命令**那 4 点加成在；出生版从第五条命令起播，
    /// 永远吃不到。
    ///
    /// 第一条命令是**十一**帧（M1002）：精灵回调跑在 `AnimateSprite` 推进之前
    /// （src/sprite.c:256-268），所以计数器排空的那一帧回调读到的
    /// `animCmdIndex` 还是 0——真机探针 f0037 就是 `cmd=1` 配 `sub=127+4`
    /// （docs/regression-m997 §1）。十条命令各十帧的图片账不变。
    #[test]
    fn the_rustle_carries_the_four_point_offset_on_its_first_command_only() {
        let mut g = game_on("Route1", 10, 11);
        g.actor.set_facing(Direction::Up);
        let mut input = InputState::new();
        input.press(GbButton::Up);
        input.begin_frame();
        g.update(&input);
        let r = &g.grass_rustles[0];
        let base = FireRedGame::subpriority_row_term(r.ty * MT, -MT / 2);
        assert_eq!(FireRedGame::rustle_subpriority(r, 0), base + 4);
        pump_frames(&mut g, GRASS_RUSTLE_FRAMES);
        assert_eq!(
            FireRedGame::rustle_subpriority(&g.grass_rustles[0], 0),
            base + 4,
            "the counter's drain frame still carries it (M1002)"
        );
        pump_frames(&mut g, 1);
        assert_eq!(FireRedGame::rustle_subpriority(&g.grass_rustles[0], 0), base);
        let mut landed = game_on("Route1", 10, 4);
        landed.actor.set_facing(Direction::Down);
        let mut input = InputState::new();
        input.press(GbButton::Down);
        for _ in 0..80 {
            input.begin_frame();
            landed.update(&input);
            if landed.actor.tile() == (10, 6) && landed.ledge_hop.is_none() {
                break;
            }
        }
        let r = landed
            .grass_rustles
            .iter()
            .find(|r| (r.tx, r.ty) == (10, 6))
            .expect("the landing rustled (10,6)");
        assert!(r.spawn);
        assert_eq!(
            FireRedGame::rustle_subpriority(r, 0),
            FireRedGame::subpriority_row_term(r.ty * MT, -MT / 2),
            "the spawn variant starts at the fifth command — no 4-point offset"
        );
    }

    #[test]
    fn party_field_moves_preserve_selected_nonlead_mon() {
        // The original CutTree/RockSmash/Strength callbacks all copy the
        // selected party slot before starting EventScript_FldEff*.
        for (map, x, y, facing, move_name, badge) in [
            ("CeruleanCity", 26, 33, Direction::Up, "CUT", "FLAG_BADGE02_GET"),
            ("MtEmber_Exterior", 29, 42, Direction::Up, "ROCK_SMASH", "FLAG_BADGE06_GET"),
            ("FuchsiaCity_WardensHouse", 12, 6, Direction::Left, "STRENGTH", "FLAG_BADGE04_GET"),
        ] {
            let mut g = game_on(map, x, y);
            let mut user = Mon::new(&g.pokedex, "SNORLAX", 30, &[move_name]);
            user.nickname = "ROCKY".into();
            g.party.push(user);
            g.actor.set_facing(facing);
            g.field_effect_args.insert(0, 0); // a previous effect used the lead
            g.set_flag(badge);
            open_mon_menu(&mut g);
            press(&mut g, GbButton::B);
            press(&mut g, GbButton::Down);
            press(&mut g, GbButton::A);
            assert_eq!(g.menu.as_ref().unwrap().party_cursor, 1, "{move_name}");
            assert_eq!(pick_mon_row(&mut g, move_name), None, "{move_name}");
            for _ in 0..240 {
                if g.show_mon.is_some() { break; }
                idle_frames(&mut g, 1);
            }
            assert_eq!(g.show_mon.as_ref().map(|effect| effect.mon), Some(1),
                "{move_name} must show the member chosen in the actual party menu");
            if move_name == "STRENGTH" {
                assert_eq!(g.script_strings[0], "ROCKY");
                let lines = page_out(&mut g, 400);
                assert!(lines.iter().any(|line| line.contains("ROCKY")), "{lines:?}");
                assert!(!lines.iter().any(|line| line.contains("CHARMANDER")), "{lines:?}");
                assert_eq!(g.flags.get("FLAG_SYS_USE_STRENGTH"), Some(true));
            }
        }
    }

    /// M809 的另一半：STRENGTH 从队伍菜单用出来之后，**推石头**才开始能动。
    /// 原作的门是 `FLAG_SYS_USE_STRENGTH`（`TryPushBoulder`，
    /// src/field_player_avatar.c:623-626），而那个旗标正是用 STRENGTH 时置起来的
    /// （`EventScript_UseStrength`）——换图时随 `ClearTempFieldEventData` 消掉。
    #[test]
    fn strength_from_the_party_page_arms_the_boulder_push() {
        // (21,45) 正对 (22,45) 的石头 —— 与 `mtember_boulder_pushes_one_tile`
        // 同一处。
        let mut g = game_on("MtEmber_Exterior", 21, 45);
        g.party[0].moves.push(("STRENGTH".to_string(), 10));
        g.set_flag("FLAG_BADGE04_GET");
        let boulders = |g: &FireRedGame| {
            on_field(g)
                .filter(|n| n.sprite_name == "pushable_boulder")
                .map(|n| n.tile())
                .collect::<Vec<_>>()
        };
        let before = boulders(&g);
        assert!(before.contains(&(22, 45)), "the map's boulder: {before:?}");
        // 没用过 STRENGTH：石头纹丝不动（原作里连提示都没有）。
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(boulders(&g), before, "no STRENGTH, no push");
        // 队伍菜单 → STRENGTH：脚本置 `FLAG_SYS_USE_STRENGTH` 并给出那句提示。
        press(&mut g, GbButton::Right); // face the boulder for the menu's check
        open_mon_menu(&mut g);
        assert_eq!(pick_mon_row(&mut g, "STRENGTH"), None, "the page closes");
        let lines = page_out(&mut g, 200);
        assert!(
            lines.iter().any(|l| l.contains("STRENGTH")),
            "`Text_MonUsedStrengthCanMoveBoulders`: {lines:?}"
        );
        assert!(lines.iter().any(|l|l.contains("CHARMANDER")),"the selected mon's actual name is in the original message: {lines:?}");
        // The restored nickname makes the real message longer. Wait for the
        // actual script/window release before using field directional input.
        field082_finish(&mut g,"party-menu Strength explanation closes before pushing");
        assert_eq!(g.flags.get("FLAG_SYS_USE_STRENGTH"), Some(true));
        // 现在推得动：原作那一幕（M810）——石头按 MOVE_SPEED_SLOWER 自己走一格，
        // 玩家原地踏步，落点结算在动作之后。
        press(&mut g, GbButton::Right);
        step(&mut g, GbButton::Right, 3);
        wait_for_the_push(&mut g);
        assert!(
            boulders(&g).contains(&(23, 45)),
            "the boulder moved one tile: {:?}",
            boulders(&g)
        );
        // 换图清掉旗标（`ClearTempFieldEventData`）：新的一层又要重新用一次。
        g.enter_map("MtEmber_Exterior", 21, 45);
        assert_ne!(g.flags.get("FLAG_SYS_USE_STRENGTH"), Some(true), "cleared");
    }

    /// M1063 量到的最近一处推石点：**园长的家**（`FuchsiaCity_WardensHouse`）的
    /// (11,6) 是 `pushable_boulder`，它守着自己的壁龛 (11,5)——壁龛里是 RARE CANDY
    /// 那口球，只能从石头这一格进（(10,5)/(11,4)/(12,5) 都是墙）。使用怪力后向西
    /// 推到 (10,6)，壁龛就通了：这正是 m27（金牙 → HM04）收尾那一次实测。
    #[test]
    fn the_wardens_boulder_opens_the_rare_candy_nook() {
        let mut g = game_on("FuchsiaCity_WardensHouse", 12, 6);
        let boulders = |g: &FireRedGame| {
            on_field(g)
                .filter(|n| n.sprite_name == "pushable_boulder")
                .map(|n| n.tile())
                .collect::<Vec<_>>()
        };
        assert_eq!(boulders(&g), vec![(11, 6)], "the house's one boulder");
        // 石头在，壁龛里的球就被它挡着：站不进去。
        assert!(collide_at(&g, 11, 6), "the boulder blocks the nook's mouth");
        // 没用 STRENGTH：纹丝不动（原作里连提示都没有）。
        step(&mut g, GbButton::Left, 3);
        assert_eq!(boulders(&g), vec![(11, 6)], "no STRENGTH, no push");
        settle_bump(&mut g);
        // 队伍菜单 → STRENGTH：`FLAG_SYS_USE_STRENGTH` 起来（原作 `TryPushBoulder` 的门）。
        g.party[0].moves.push(("STRENGTH".to_string(), 10));
        g.set_flag("FLAG_BADGE04_GET"); // the party page's own badge gate
        press(&mut g, GbButton::Left); // face the boulder for the menu's check
        open_mon_menu(&mut g);
        assert_eq!(pick_mon_row(&mut g, "STRENGTH"), None, "the page closes");
        let lines=page_out(&mut g, 200);
        assert!(lines.iter().any(|l|l.contains("CHARMANDER")),"the actual Strength user is named: {lines:?}");
        field082_finish(&mut g,"Warden's nook: finish the real Strength explanation before field input");
        assert_eq!(g.flags.get("FLAG_SYS_USE_STRENGTH"), Some(true));
        // 向西推动：石头走一格到 (10,6)，玩家原地踏步，壁龛通了。
        press(&mut g, GbButton::Left);
        step(&mut g, GbButton::Left, 3);
        wait_for_the_push(&mut g);
        assert_eq!(boulders(&g), vec![(10, 6)], "one push, one tile west");
        assert!(!collide_at(&g, 11, 6), "the nook's mouth is open now");
        // 落点进存档（`DoBoulderFinish` 的 `boulder_moves`）。
        let restored = SaveState::from_json(&g.to_save().to_json()).unwrap();
        assert!(
            restored.boulder_moves.iter().any(|b| {
                b.map == "FuchsiaCity_WardensHouse"
                    && b.x == 11
                    && b.y == 6
                    && b.nx == 10
                    && b.ny == 6
            }),
            "boulder move recorded"
        );
    }

    /// M1063：金牙那口球（`SafariZone_West` 的 (28,14)，`SafariZone_West_EventScript_ItemGoldTeeth`
    /// → `finditem ITEM_GOLD_TEETH`）挂在西北那片高地上，只有 NORTH 区的**西口**
    /// (10,34)/(11,34) → WEST (30,5)/(31,5) 这一点能到：从西口落点 (31,5) 沿 x=31
    /// 的走道下去十一格就是它，而东口 (38,5) 那边连不到（同 M1050 的单口判据）。
    #[test]
    fn the_gold_teeth_ball_hangs_off_the_west_mouth_only() {
        let g = game_on("SafariZone_West", 31, 5);
        let snap = g.debug_map_snapshot();
        let elev: Vec<&str> = snap["elev"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r.as_str().unwrap())
            .collect();
        let mut seen = std::collections::HashSet::new();
        let mut q = std::collections::VecDeque::from([(31i32, 5i32)]);
        seen.insert((31, 5));
        while let Some((x, y)) = q.pop_front() {
            for (dx, dy) in [(0i32, -1i32), (0, 1), (-1, 0), (1, 0)] {
                let to = (x + dx, y + dy);
                if !(0..g.map.map_width() as i32).contains(&to.0)
                    || !(0..g.map.map_height() as i32).contains(&to.1)
                    || seen.contains(&to)
                    || !elevation_step_ok(&g, (x, y), to)
                {
                    continue;
                }
                seen.insert(to);
                q.push_back(to);
            }
        }
        assert!(seen.contains(&(28, 15)), "the ball's own approach is eleven steps down the lane");
        assert!(seen.contains(&(12, 8)), "and the Secret House's region is the same one");
        // 那口球本身：脚本名与它的隐藏旗标（`finditem` 的链）。
        let ball = g
            .events
            .objects
            .iter()
            .find(|o| (o.x, o.y) == (28, 14))
            .expect("the GOLD TEETH's ball is on the map");
        assert_eq!(ball.script, "SafariZone_West_EventScript_ItemGoldTeeth");
        assert_eq!(ball.flag.as_deref(), Some("FLAG_HIDE_SAFARI_ZONE_WEST_GOLD_TEETH"));
        assert_eq!(ball.item.as_deref(), Some("GOLD_TEETH"));
        assert_eq!(elev[15].split_at(28).1.chars().next().unwrap(), '3', "the ball's ground");
    }

    /// M1063 量到的推石点现状：**Route 20 的 OnTransition** 会在每次过海时重置
    /// 海之洞穴的落石链（`ResetSeafoamBouldersForB3F/B4F`，语料里的可跑脚本：
    /// `call_if_unset FLAG_STOPPED_SEAFOAM_B3F_CURRENT` → 把 B1F/B2F/B3F 三对的
    /// 隐藏旗标立起来、1F 那一对放回去），所以 m24 过海之后洞里只剩 1F 的两块
    /// (22,12)/(32,9) —— 作业单推荐的 B1F/B2F 那两块*不在图上*。
    #[test]
    fn route_20s_reset_leaves_only_the_first_floor_boulders() {
        let mut g = game_on("Route20", 100, 12);
        // 引擎自己的 `enter_map` 才是 OnTransition 的落点：从 1F 走出来过一次。
        g.enter_map("SeafoamIslands_1F", 27, 13);
        let boulders = |g: &FireRedGame| {
            on_field(g)
                .filter(|n| n.sprite_name == "pushable_boulder")
                .map(|n| n.tile())
                .collect::<Vec<_>>()
        };
        assert_eq!(boulders(&g), vec![(22, 12), (32, 9)], "1F's pair stands");
        g.enter_map("Route20", 100, 12); // 过海 -> OnTransition
        assert!(g.has_flag("FLAG_HIDE_SEAFOAM_B1F_BOULDER_1"));
        assert!(g.has_flag("FLAG_HIDE_SEAFOAM_B2F_BOULDER_1"));
        g.enter_map("SeafoamIslands_B1F", 10, 6);
        assert!(boulders(&g).is_empty(), "B1F's boulders are hidden again");
        g.enter_map("SeafoamIslands_B2F", 7, 4);
        assert!(boulders(&g).is_empty(), "B2F's too");
        assert_eq!(boulders(&game_on("SeafoamIslands_1F", 27, 13)), vec![(22, 12), (32, 9)],
                   "1F's pair is what a Route 20 crossing leaves");
    }

    /// M1064：22 号道路那排栅栏（x=33 的 y=4..6 三格）是东西两半早先唯一的过路
    /// ——晚场对手的两组 coord 行就压在上面：`VAR_MAP_SCENE_ROUTE22` 读 1 时是
    /// 开局那三行，读 3 时是 GIOVANNI 倒下之后（`ViridianCity_Gym/scripts.inc:21`
    /// 的 `setvar … 3`）的三行。八枚徽章在手也绕不过去：西半的道馆门房只能靠游过
    /// 中间的池塘（HM03）才到得了，而池塘的北岸就在这三行的西边。
    #[test]
    fn route22s_fence_row_carries_the_late_rivals_trigger() {
        // 数据：同一排三格上武装两组（1 与 3），脚本各是早/晚两族。
        let g = game_on("Route22", 34, 5);
        let rows: Vec<(i32, i32, String, String)> = g
            .events
            .coord_events
            .iter()
            .filter(|c| c.x == 33 && (4..=6).contains(&c.y))
            .map(|c| (c.x, c.y, c.var.clone(), c.var_value.clone()))
            .collect();
        assert_eq!(rows.len(), 6, "three tiles, two arming values: {rows:?}");
        for value in ["1", "3"] {
            for y in 4..=6 {
                assert!(
                    rows.iter().any(|r| r.0 == 33 && r.1 == y
                        && r.2 == "VAR_MAP_SCENE_ROUTE22" && r.3 == value),
                    "(33,{y}) arms at VAR_MAP_SCENE_ROUTE22 == {value}"
                );
            }
        }
        assert!(
            g.events
                .coord_events
                .iter()
                .filter(|c| c.x == 33 && c.var == "VAR_MAP_SCENE_ROUTE22")
                .all(|c| c
                    .script
                    .as_deref()
                    .is_some_and(|s| s.starts_with("Route22_EventScript_"))
            ),
            "the rows run the map's own scripts"
        );
        // 行为：VAR 读 3 时走上那一格，晚场对手自己进场并开口（`addobject` +
        // 走位 + 第一句台词）；VAR 读 4（打过了）时同一格是普通地板。
        // 站立面向对不上时先付转身的 8 帧 beat，`step` 把这个 beat 也算进去。
        let mut g2 = game_on("Route22", 34, 5);
        g2.vars.set("VAR_MAP_SCENE_ROUTE22", 3);
        step_onto(&mut g2, GbButton::Left, (33, 5), 240);
        for _ in 0..240 {
            if g2.dialogue.is_some() {
                break;
            }
            pump_frames(&mut g2, 1);
        }
        assert_eq!(g2.actor.tile(), (33, 5), "the fence row is stepped onto");
        assert!(field082_registered_text(&g2).is_some(), "the late rival's own boxes open");
        assert!(
            on_field(&g2).any(|n| n.sprite_name == "blue"),
            "he was added to the field for the scene"
        );
        let mut g3 = game_on("Route22", 34, 5);
        g3.vars.set("VAR_MAP_SCENE_ROUTE22", 4);
        g3.set_flag("FLAG_HIDE_ROUTE_22_RIVAL");
        g3.enter_map("Route22", 34, 5);   // the object table is built at load
        step_onto(&mut g3, GbButton::Left, (33, 5), 240);
        pump_frames(&mut g3, 90);
        assert_eq!(g3.actor.tile(), (33, 5));
        assert!(field082_registered_text(&g3).is_none(), "a beaten rival's row is plain floor");
        // 站着的对手本体是端口自己的 revealed_on_entry 约定（脚本型对手由
        // "进图即现身"托住），旗标不决定他在不在场上——这条行只判"安静"。
    }

    /// M1064：23 号道路的八道徽章关卡。判据是 ROM 旗标（`FLAG_BADGE01..08_GET`）
    /// 加一个记进度的 `VAR_MAP_SCENE_ROUTE23`：每道门的 coord 行在 var 还读上一
    /// 档时才武装（门房那关是 0，路上七关是 1..7），认出就 `copyvar` 把 var 抬上
    /// 去；不够则印拒绝词、把玩家推回南边一格（`Route23_Movement_WalkDown`）。
    #[test]
    fn route23s_gates_ask_for_their_own_badge() {
        // 数据：七位警官各一档，行上的 var_value 正好是 1..=7。
        let g = game_on("Route23", 8, 152);
        let tiers: std::collections::BTreeSet<i32> = g
            .events
            .coord_events
            .iter()
            .filter(|c| c.var == "VAR_MAP_SCENE_ROUTE23")
            .map(|c| c.var_value.parse().unwrap())
            .collect();
        assert_eq!(
            tiers,
            (1..=7).collect::<std::collections::BTreeSet<i32>>(),
            "the seven policemen's rows cover tiers 1..7"
        );
        assert_eq!(
            g.events.objects.iter().filter(|o| o.graphics_id
                == "OBJ_EVENT_GFX_POLICEMAN").count(),
            7,
            "seven guards on the road"
        );
        // 行为：门房那关（`Route22_NorthEntrance` 的 (7,2)，VAR 读 0）——
        // 取得徽章才放行；馆主战胜利记录不代替原作授予徽章的旗标。
        let mut g2 = game_on("Route22_NorthEntrance", 7, 3);
        g2.defeated_trainers = vec!["LEADER_BROCK".into()];
        g2.set_flag("FLAG_BADGE01_GET");
        step_onto(&mut g2, GbButton::Up, (7, 2), 240);
        until_dialogue(&mut g2, 90);
        let said = drive_scene_pressing(&mut g2, 400);
        assert_eq!(g2.actor.tile().1, 2, "the guard's own row is stepped on");
        assert_eq!(
            g2.vars.get("VAR_MAP_SCENE_ROUTE23"),
            1,
            "the BOULDER BADGE is recognized"
        );
        assert!(said.join(" ").contains("BOULDERBADGE"), "{said:?}");
        let mut g3 = game_on("Route22_NorthEntrance", 7, 3);
        step(&mut g3, GbButton::Up, STEP);
        until_dialogue(&mut g3, 90);
        let refused = field082_registered_text(&g3).unwrap_or_default();
        assert!(refused.contains("allowed through"), "{refused}");
        drive_scene_pressing(&mut g3, 400);
        idle_frames(&mut g3, 24);
        assert_eq!(g3.vars.get("VAR_MAP_SCENE_ROUTE23"), 0, "no badge, no tier");
        assert_eq!(g3.actor.tile().1, 3, "the refusal walks the player back");
        // 路上的一关：var 读 1 时 CASCADE 关卡武装，认 MISTY 才抬到 2。
        let mut g4 = game_on("Route23", 13, 150);
        g4.vars.set("VAR_MAP_SCENE_ROUTE23", 1);
        g4.defeated_trainers = vec!["LEADER_MISTY".into()];
        g4.set_flag("FLAG_BADGE02_GET");
        step_onto(&mut g4, GbButton::Up, (13, 149), 240);
        until_dialogue(&mut g4, 90);
        drive_scene_pressing(&mut g4, 400);
        assert_eq!(g4.actor.tile().1, 149, "the Cascade gate's row is stepped on");
        assert_eq!(g4.vars.get("VAR_MAP_SCENE_ROUTE23"), 2);
        let mut g5 = game_on("Route23", 13, 150);
        g5.vars.set("VAR_MAP_SCENE_ROUTE23", 1);
        step(&mut g5, GbButton::Up, STEP);
        until_dialogue(&mut g5, 90);
        let refused = field082_registered_text(&g5).unwrap_or_default();
        assert!(refused.contains("only if you have"), "{refused}");
        drive_scene_pressing(&mut g5, 400);
        // 推回是脚本自己的 `applymovement LOCALID_PLAYER Route23_Movement_WalkDown`，
        // 落在这趟场景交回场地之后：给它几步再读坐标。
        idle_frames(&mut g5, 24);
        assert_eq!(g5.vars.get("VAR_MAP_SCENE_ROUTE23"), 1, "one badge short");
        assert_eq!(g5.actor.tile().1, 150, "and the road pushes back");
    }

    /// M1064：胜利之路 2F 的第二个开关。(6,17) 那块石头（房间里唯一能到
    /// (2,19) 按钮的那块）走西 2、南 2、西 2 就压在按钮上，`setblock` 换掉
    /// (13,10)/(13,11) 的岩壁——2F 西半到正厅的那道墙，腿走的就是这里。
    #[test]
    fn victory_roads_second_switch_opens_the_west_wall() {
        let mut g = game_on("VictoryRoad_2F", 4, 19);
        assert!(g.map.is_blocked(13, 10) && g.map.is_blocked(13, 11),
                "the west wall starts closed");
        // 预置那块石头到 (3,19)：链上的落点就是它的位置——这是**同一次拜访里**
        // 的状态，所以用镜头刷新的那次 spawn（`respawn_objects`），不是载图
        // （载图按原作会把链丢掉、石头回模板位，见 `drop_boulder_pushes_for`）。
        g.boulder_moves.push(firered_data::BoulderMove {
            map: "VictoryRoad_2F".into(),
            x: 6,
            y: 17,
            nx: 3,
            ny: 19,
        });
        place_boulders_by_chain(&mut g);
        assert!(
            on_field(&g).any(|n| n.sprite_name == "pushable_boulder"
                && n.tile() == (3, 19)),
            "the switch's own boulder rests beside the button {:?}", boulder_tiles(&g)
        );
        g.set_flag("FLAG_SYS_USE_STRENGTH");
        step(&mut g, GbButton::Left, 3); // the push starts
        wait_for_the_push(&mut g);
        assert_eq!(g.vars.get("VAR_MAP_SCENE_VICTORY_ROAD_2F_BOULDER1"),0,"RunTasks schedules the floor script for the next callback");
        let label=g.events.coord_events.iter().find(|e|(e.x,e.y)==(2,19)).unwrap().script.as_deref().unwrap();
        assert_eq!(g.script_run.as_ref().map(|r|r.label.as_str()),Some(label));
        field082_finish(&mut g,"original Victory Road floor switch, sound wait and template copy");
        assert_eq!(g.sfx.recent().iter().filter(|e|e.name=="SE_ICE_BREAK").count(),1);

        assert!(
            on_field(&g).any(|n| n.sprite_name == "pushable_boulder"
                && n.tile() == (2, 19)),
            "one push puts it on the button"
        );
        assert_eq!(
            g.vars.get("VAR_MAP_SCENE_VICTORY_ROAD_2F_BOULDER1"),
            100,
            "the button's own var"
        );
        assert!(!g.map.is_blocked(13, 10) && !g.map.is_blocked(13, 11),
                "the west wall is the open passage now");
        // 开过的墙进存档：重载以后还是通的。
        let restored = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut g2 = FireRedGame::new("VictoryRoad_2F").unwrap();
        g2.load_save(&restored);
        assert!(!g2.map.is_blocked(13, 10) && !g2.map.is_blocked(13, 11));
    }

    /// M811：队伍菜单里那几行不需要眼前对象的秘传技，按原作的 `SetUpFieldMove_*`
    /// 接上——FLASH（洞窟且未点灯）、TELEPORT（`Overworld_MapTypeAllowsTeleportAndFly`
    /// 的四种地图 + 有回复点）、DIG（有脱出点）、SWEET SCENT（永不拒绝）。拒绝时印
    /// 的是队伍页自己那行（`gText_CantUseHere` / `gText_InUseAlready_PM`）。
    #[test]
    fn the_party_page_runs_the_other_field_moves() {
        // FLASH：Rock Tunnel 一类的 `requires_flash` 洞窟才成。
        let mut g = game_on("RockTunnel_1F", 12, 33);
        g.party[0].moves.push(("FLASH".to_string(), 15));
        g.set_flag("FLAG_BADGE01_GET"); // FLASH is index 0: BADGE01
        assert!(g.darkness_active(), "the cave is dark");
        open_mon_menu(&mut g);
        assert_eq!(
            pick_mon_row(&mut g, "FLASH"),
            Some(String::new()),
            "the page remains visible during its exit fade"
        );
        assert!(!g.flash_active, "the flag waits for ShowMon cleanup");
        for _ in 0..600 {
            g.update(&InputState::new());
            if g.flash_active && g.flash_screen.level == 0 && !g.field_controls_locked() {
                break;
            }
        }
        assert!(g.flash_active, "`FlagSet(FLAG_SYS_FLASH_ACTIVE)`");
        assert_eq!(
            g.flash_screen.level, 0,
            "original animateflash/setflashlevel finished"
        );
        assert!(!g.darkness_active(), "and it renders bright");
        // Arriving outdoors clears the chain; re-entering the cave is dark
        // again (overworld.c:803).
        g.enter_map("Route4", 6, 4);
        assert!(!g.flash_active, "outdoor arrival clears the flag");
        g.enter_map("RockTunnel_1F", 12, 33);
        assert!(g.darkness_active(), "re-entry needs FLASH again");
        // 已经点着：`DisplayCantUseFlashMessage` 的 `PARTY_MSG_ALREADY_IN_USE`。
        let mut lit = game_on("RockTunnel_1F", 12, 33);
        lit.party[0].moves.push(("FLASH".to_string(), 15));
        lit.set_flag("FLAG_BADGE01_GET");
        lit.flash_active = true;
        open_mon_menu(&mut lit);
        assert_eq!(
            pick_mon_row(&mut lit, "FLASH").as_deref(),
            Some("This is in use already.")
        );
        // 非洞窟：`PARTY_MSG_CANT_USE_HERE`。
        let mut outside = game_on("Route1", 10, 6);
        outside.party[0].moves.push(("FLASH".to_string(), 15));
        outside.set_flag("FLAG_BADGE01_GET"); // the badge gate comes first
        open_mon_menu(&mut outside);
        assert_eq!(
            pick_mon_row(&mut outside, "FLASH").as_deref(),
            Some("Can't use that here.")
        );
        // TELEPORT：地图类型允许 + 有回复点 → 原作那句问句（带地名）→ YES 回去。
        let mut t = game_on("Route1", 10, 6);
        t.party[0].moves.push(("TELEPORT".to_string(), 15));
        t.last_heal = Some(("CeruleanCity_PokemonCenter_1F".into(), 7, 4));
        t.last_heal_warp =
            firered_data::heal_locations::LastHealWarp::from_legacy(t.last_heal.as_ref());
        open_mon_menu(&mut t);
        assert_eq!(
            pick_mon_row(&mut t, "TELEPORT"),
            None,
            "the page closes for the ask"
        );
        until_choice(&mut t);
        let ask = field082_registered_text(&t).unwrap_or_default();
        assert!(
            ask.contains("Want to return to the healing spot") && ask.contains("CERULEAN CITY"),
            "`gText_ReturnToHealingSpot` names the place: {ask:?}"
        );
        press(&mut t, GbButton::A); // YES
                                    // `FieldCallback_Teleport`: the "show mon" beat comes first (M814) and
                                    // the warp is the effect's own last act.
        assert!(t.show_mon.is_some(), "the effect starts on YES");
        assert_eq!(
            t.show_mon.as_ref().map(|e| e.indoor),
            Some(false),
            "Route 1 is outdoors: the window opens from a dot"
        );
        wait_for_show_mon(&mut t);
        assert_eq!(
            t.map.name(),
            "Route1",
            "ShowMon creates the teleport task; it does not warp"
        );
        assert!(t.teleport_task.is_some());
        for _ in 0..500 {
            if t.teleport_task.is_none() {
                break;
            }
            pump_frames(&mut t, 1);
        }
        assert!(
            t.teleport_task.is_none(),
            "arrival spin completed and controls returned"
        );
        assert_eq!(
            t.map.name(),
            "CeruleanCity",
            "TELEPORT uses the outdoor last-heal warp"
        );
        assert_eq!(
            t.actor.tile(),
            (22, 20),
            "original Cerulean last-heal coordinates"
        );
        // 洞窟里 TELEPORT 不行（`MAP_TYPE_UNDERGROUND` 不在那四种里）。
        let mut cave = game_on("MtMoon_1F", 5, 5);
        cave.party[0].moves.push(("TELEPORT".to_string(), 15));
        open_mon_menu(&mut cave);
        assert_eq!(
            pick_mon_row(&mut cave, "TELEPORT").as_deref(),
            Some("Can't use that here.")
        );
        // DIG：有脱出点才成，问句用的是脱出点的地名。
        let mut d = game_on("MtMoon_1F", 5, 5);
        d.party[0].moves.push(("DIG".to_string(), 15));
        d.set_escape_warp("Route3", -1, 4, 6);
        open_mon_menu(&mut d);
        assert_eq!(pick_mon_row(&mut d, "DIG"), None);
        until_choice(&mut d);
        let ask = field082_registered_text(&d).unwrap_or_default();
        assert_eq!(
            d.dialogue.as_ref().unwrap().pages[0].lines.len(),
            2,
            "DIG question native newline"
        );
        assert!(
            ask.contains("Want to escape from here and return") && ask.contains("ROUTE 3"),
            "`gText_EscapeFromHereAndReturnTo`: {ask:?}"
        );
        press(&mut d, GbButton::A); // YES
        assert!(
            d.show_mon.as_ref().map(|e| e.indoor) == Some(true),
            "Mt. Moon is underground: the indoor banner variant"
        );
        wait_for_show_mon(&mut d);
        assert_eq!(d.map.name(), "MtMoon_1F");
        assert!(d.rope_task.is_some());
        finish_rope_for_test(&mut d);
        assert_eq!(
            d.map.name(),
            "Route3",
            "DIG took the escape warp after the full task"
        );
        // SWEET SCENT：原作的 `SetUpFieldMove_SweetScent` 永不拒绝。
        let mut s = game_on("Route1", 10, 6); // a grass tile, like its own test
        s.party[0].moves.push(("SWEET_SCENT".to_string(), 15));
        open_mon_menu(&mut s);
        assert_eq!(pick_mon_row(&mut s, "SWEET_SCENT"), None, "the page closes");
        assert!(
            s.show_mon.is_some(),
            "SWEET SCENT shows the chosen mon first"
        );
        for _ in 0..500 {
            if s.pending_encounter.is_some() || s.battle.is_some() {
                break;
            }
            idle_frames(&mut s, 1);
        }
        assert!(
            s.pending_encounter.is_some() || s.battle.is_some(),
            "one use rolls the tile after the original effect, without retries"
        );
        idle_frames(&mut s, 1);
        pump_encounter(&mut s);
        let species = s
            .battle
            .as_ref()
            .expect("Sweet Scent entered its encounter")
            .enemy
            .species
            .clone();
        // The encounter roll only creates the opponent. DrawTrainers in the
        // original wild opening records its real identity in the Pokédex later.
        for _ in 0..1000 {
            if s.dex_seen.contains(&species) {
                break;
            }
            s.update(&InputState::new());
        }
        assert!(
            s.dex_seen.contains(&species),
            "the actual wild opening records the encountered species as seen"
        );
        // 没有遭遇表的格子（室内）：`EventScript_FailSweetScent` 那句。
        let mut house = game_on("PalletTown_PlayersHouse_1F", 4, 6);
        house.party[0].moves.push(("SWEET_SCENT".to_string(), 15));
        open_mon_menu(&mut house);
        assert_eq!(pick_mon_row(&mut house, "SWEET_SCENT"), None);
        assert!(house.pending_encounter.is_none());
        for _ in 0..600 {
            if field082_registered_text(&house).is_some() {
                break;
            }
            idle_frames(&mut house, 1);
        }
        assert_eq!(
            field082_registered_text(&house).as_deref(),
            Some("Looks like there's nothing here‥")
        ); // native glyph 0xB0
        assert!(house.notice.is_none());
    }

    /// M812：SOFTBOILED / MILK DRINK 的场地上用（`SetUpFieldMove_SoftBoiled` +
    /// `ChooseMonForSoftboiled`，src/fldeff_softboiled.c:16-34 / :36-73）：
    /// **用者**先自付自身上限 1/5 的 HP，选中的那只回同样多（按它自己的上限封顶），
    /// 页面上印 "{谁} 的 HP 由 {n} 点回复"；用者自己 HP ≤ 上限/5 是队伍页那行
    /// `Not enough HP‥`；选中倒下 / 满血 / 就是用者自己，都是
    /// `This can't be used on that POKéMON.`。
    #[test]
    fn softboiled_spends_the_users_hp_on_a_member() {
        let mut g = game_on("Route1", 10, 6);
        g.party.clear();
        let mut user = Mon::new(&g.pokedex, "CHANSEY", 30, &["SOFT_BOILED", "TACKLE"]);
        user.max_hp = 60;
        user.hp = 60;
        let mut hurt = Mon::new(&g.pokedex, "PIDGEY", 10, &["TACKLE"]);
        hurt.max_hp = 40;
        hurt.hp = 10;
        g.party.push(user);
        g.party.push(hurt);
        open_mon_menu(&mut g); // the page for slot 0, the user
        assert_eq!(
            pick_mon_row(&mut g, "SOFT_BOILED").as_deref(),
            Some("Use on which POKéMON?"),
            "`ChooseMonForSoftboiled`: the same page asks who gets it"
        );
        // Itself: refused, and the page goes back to asking.
        choose_party_slot(&mut g, 0);
        assert_eq!(g.party[0].hp, 60, "nothing was spent");
        assert!(
            g.menu
                .as_ref()
                .map(|m| m.message.contains("can't be used on"))
                .unwrap_or(false),
            "`gText_CantBeUsedOnPkmn`: {:?}",
            g.menu.as_ref().map(|m| m.message.clone())
        );
        // An already-full member: refused too.
        g.party[1].hp = g.party[1].max_hp;
        choose_party_slot(&mut g, 1);
        assert_eq!(g.party[0].hp, 60, "still nothing spent");
        assert!(g.menu.as_ref().map(|m| m.message.contains("can't be used on")).unwrap_or(false));
        // The hurt member: the user pays 60 / 5 = 12 and PIDGEY gets them.
        g.party[1].hp = 10;
        choose_party_slot(&mut g, 1);
        assert_eq!(g.party[0].hp, 48, "the user paid its own maxHp/5");
        assert_eq!(g.party[1].hp, 22, "and the member got them back");
        assert_eq!(
            g.menu.as_ref().map(|m| m.message.clone()),
            Some("PIDGEY's HP was restored\nby 12 point(s).".to_string()),
            "`gText_PkmnHPRestoredByVar2` with the amount actually restored"
        );
        // A fainted member: refused as well.
        g.party[1].hp = 0;
        choose_party_slot(&mut g, 1);
        assert!(g.menu.as_ref().map(|m| m.message.contains("can't be used on")).unwrap_or(false));
        // The user at or below a fifth of its own HP: the page's own line.
        g.menu = None;
        g.party[0].hp = 12;
        open_mon_menu(&mut g);
        assert_eq!(
            pick_mon_row(&mut g, "SOFT_BOILED").as_deref(),
            Some("Not enough HP\u{2025}")
        );
    }

    /// See a "show mon" beat out (`Task_ShowMon_Outdoors` / `_Indoors`): its
    /// own task runs ~100 frames and the warp it may carry lands on the last
    /// one.
    fn wait_for_show_mon(g: &mut FireRedGame) {
        for _ in 0..240 {
            if g.show_mon.is_none() {
                return;
            }
            pump_frames(g, 1);
        }
        panic!("the show-mon beat never ended");
    }

    /// The open party chooser (`open_party_pick`): walk onto `slot` and take it.
    fn choose_party_slot(g: &mut FireRedGame, slot: usize) {
        pump_menu_entry(g);
        for _ in 0..10 {
            let cur = g.menu.as_ref().map(|m| m.party_cursor).unwrap_or(0);
            if cur == slot {
                break;
            }
            press(g, if cur < slot { GbButton::Down } else { GbButton::Up });
        }
        press(g, GbButton::A);
        idle_frames(g, 2);
    }

    /// M814：秘传技都从「放出宝可梦」那一拍开始（`Task_ShowMon_Outdoors`，
    /// src/field_effect.c:2601-2730 + `Task_FieldEffectShowMon_*`，
    /// src/fldeff_rocksmash.c:39-96）：玩家先做 24 帧投掷姿势，接着窗口从屏幕正中
    /// 一个 2×2 的点擦开（每帧左扩 16px、上下各 2px），宝可梦前图从 x=320 每帧
    /// 20px 滑到 120、停 30 帧（带叫声）再滑出，最后窗口收拢回中缝。`waitstate`
    /// 全程等它，收尾才轮到 `EventScript_CutTreeDown`；CUT / ROCK SMASH 也在这
    /// 一拍里记一次 `GAME_STAT_USED_*`。
    #[test]
    fn a_field_move_opens_with_the_show_mon_beat() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("CeruleanCity", 26, 33);
        g.party[0].moves.push(("CUT".to_string(), 10));
        g.set_flag("FLAG_BADGE02_GET");
        press(&mut g, GbButton::Up); // face the tree
        press(&mut g, GbButton::A); // the tree's own script
        let mut steps: Vec<u8> = Vec::new();
        let mut mon_xs: Vec<i32> = Vec::new();
        let mut open_frames: Vec<Vec<u8>> = Vec::new();
        let mut saw_toss = false;
        for _ in 0..400 {
            // The ask and used-move line may belong to the native printer.
            scene_text_step(&mut g);
            let Some((step, toss, mon_x, open)) = g
                .show_mon
                .as_ref()
                .map(|e| (e.step, e.toss, e.mon_x, e.open))
            else {
                if g.script_run.is_none() {
                    break; // the scene is over
                }
                continue;
            };
            saw_toss |= toss > 0;
            if !steps.contains(&step) {
                steps.push(step);
            }
            if step == 3 {
                mon_xs.push(mon_x);
                let _ = open;
                if open_frames.len() < 3 {
                    let mut fb = FrameBuffer::new(
                        RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                        Rgba::new(0, 0, 0, 255),
                    );
                    g.draw(&mut fb);
                    open_frames.push(fb.data.clone());
                }
            }
        }
        assert!(saw_toss, "the player's own toss pose comes first");
        assert!(steps.contains(&1) && steps.contains(&2), "the streaks load and the window opens");
        assert!(steps.contains(&3), "the mon's own slide");
        assert!(steps.contains(&4), "and the window closes again");
        assert!(
            mon_xs.iter().any(|x| *x <= 0x78),
            "the mon reaches x = 0x78: {mon_xs:?}"
        );
        let first = mon_xs.first().copied().unwrap_or(0);
        let last = mon_xs.last().copied().unwrap_or(0);
        assert!(
            first == 0x140 && last <= -0x3C,
            "it slides in from the right edge and back out past the left \
             (`SpriteCB_FieldMoveMonSlideOffscreen` stops once x < -0x40, so the \
             last frame it is still on step 3 is one step short of that): \
             {first} -> {last}"
        );
        assert!(
            mon_xs.iter().filter(|x| **x == 0x78).count() >= 30,
            "`sprite->data[1] = 30`: it holds thirty frames once it lands"
        );
        // The streak layer is drawn and moves (the ROM scrolls BG0 16px a
        // frame while the window is open).
        assert!(open_frames.len() >= 2, "the beat draws while it is open");
        assert_ne!(open_frames[0], open_frames[1], "the streaks sweep a frame at a time");
        // The scene's own end: the stat, the fall, and the script resumed.
        assert_eq!(g.game_stats.get("GAME_STAT_USED_CUT"), 1, "the use was counted");
        assert!(
            !on_field(&g).any(|n| n.is_cut_tree && n.tile() == (26, 32)),
            "`EventScript_CutTreeDown` ran after the beat"
        );
        assert!(g.show_mon.is_none() && g.script_overlay.is_none());
    }

    /// M815：室内那套（`Task_ShowMon_Indoors`，src/field_effect.c:2750-2850）——
    /// 窗口本身就是 `(0,0x28)-(0xF0,0x78)` 那条**固定**带（不是从点擦开），
    /// streak 以"横幅"滑进来（`SlideIndoorBannerOnscreen`：每帧 2px、共 32），
    /// 滑完才轮到宝可梦，收尾横幅再滑出去。洞窟里的碎岩走的就是这一套
    /// （`FldEff_FieldMoveShowMon` 按地图类型分派，`MAP_TYPE_UNDERGROUND` 算室内）。
    #[test]
    fn a_field_move_indoors_slides_the_banner_in() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("CeruleanCave_B1F", 36, 1);
        g.party[0].moves.push(("ROCK_SMASH".to_string(), 15));
        g.set_flag("FLAG_BADGE06_GET");
        press(&mut g, GbButton::Right); // face the rock at (37,1)
        press(&mut g, GbButton::A);
        let mut banners: Vec<i32> = Vec::new();
        let mut windows: Vec<(i32, i32, i32, i32)> = Vec::new();
        let mut said: Vec<String> = Vec::new();
        let mut drew = false;
        for _ in 0..400 {
            if let Some(t) = field082_text_now(&g) {
                if said.last() != Some(&t) {
                    said.push(t);
                }
            }
            scene_text_step(&mut g);
            let Some((step, banner, window, indoor)) = g
                .show_mon
                .as_ref()
                .map(|e| (e.step, e.banner, e.window, e.indoor))
            else {
                if g.script_run.is_none() {
                    break;
                }
                continue;
            };
            assert!(indoor, "a cave is `MAP_TYPE_UNDERGROUND`: the indoor task");
            if step == 2 {
                banners.push(banner);
                windows.push(window);
                if banner > 0 && banner < 32 && !drew {
                    drew = true;
                    let mut fb = FrameBuffer::new(
                        RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                        Rgba::new(0, 0, 0, 255),
                    );
                    g.draw(&mut fb); // the banner is on the screen mid-slide
                }
            }
        }
        assert!(
            banners.windows(2).any(|w| w[1] > w[0]),
            "the banner slides on two pixels a frame: {banners:?}"
        );
        assert!(
            banners.iter().any(|b| *b >= 30),
            "and reaches its own width (the frame that hits 32 moves on to the \
             mon in the same tick): {banners:?}"
        );
        assert!(
            windows.iter().all(|w| *w == (0, 0x28, 0xF0, 0x78)),
            "indoors the band is fixed: {windows:?}"
        );
        // The banner's "used {MOVE}!" line buffers the move through
        // `buffermovename` (the script's own `{STR_VAR_2}`), so a two-word
        // field move keeps its space rather than losing the separator the font
        // has no glyph for (M858).
        assert!(
            said.iter().any(|t| t.contains("used ROCK SMASH!")),
            "the banner names the move the ROM's way: {said:?}"
        );
        assert!(drew, "the banner is drawn while it slides");
        assert!(
            !on_field(&g).any(|n| n.sprite_name == "rock_smash_rock" && n.tile() == (37, 1)),
            "the rock broke after the beat"
        );
        assert_eq!(g.game_stats.get("GAME_STAT_USED_ROCK_SMASH"), 1);
    }

    /// M859: the party page's bouncing icon runs off `party_age`, and that
    /// clock's *zero* is the page's own first frame — the frame the fade-in
    /// starts, which is also where the ROM's icon takes its first
    /// `SpriteCB_BouncePartyMonIcon` call (tools/mgba/party_probe.lua: the
    /// savestate's page lands 44 frames after the A press and the icon's first
    /// bounce is that frame).  The frame that takes the POKéMON row is not it.
    #[test]
    fn the_party_icons_clock_starts_with_the_page() {
        let mut g = game_on("PalletTown", 10, 10);
        press(&mut g, GbButton::Start);
        pump_menu(&mut g);
        menu_cursor_to(&mut g, "POKéMON");
        // The A that takes the row: one frame, no pumps (the page's own entry
        // is what follows), and the clock has not started.
        let mut pressing = InputState::new();
        pressing.begin_frame();
        pressing.press(GbButton::A);
        g.update(&pressing);
        assert_eq!(g.menu.as_ref().unwrap().party_age, 0, "not before the page");
        // The entry runs locked; the frame it lands on is age 0.
        let mut idle = InputState::new();
        let mut landed = None;
        for _ in 0..90 {
            idle.begin_frame();
            g.update(&idle);
            let m = g.menu.as_ref().expect("the menu");
            if m.state == crate::battle::MenuState::Party {
                landed = Some(m.party_age);
                break;
            }
        }
        assert_eq!(landed, Some(0), "the page's own first frame is age 0");
        // …and it counts one a frame from there.
        idle.begin_frame();
        g.update(&idle);
        assert_eq!(g.menu.as_ref().unwrap().party_age, 1);
        pump_frames(&mut g, 6);
        assert_eq!(g.menu.as_ref().unwrap().party_age, 7, "seven frames, one a frame");
        // The page's own entry (its fade-in) still owns the input: wait it out
        // before pressing anything (`MenuEntry::FadeIn` swallows the frames).
        pump_menu_entry(&mut g);
        // …and the clock starts over when the page comes up again: back out to
        // the field and walk in the same way.
        press(&mut g, GbButton::B);   // the party page -> the START menu
        pump_frames(&mut g, 20);
        pump_menu(&mut g); // Return callback waits for redraw and field fade.
        press(&mut g, GbButton::B);   // the START menu -> the field
        pump_frames(&mut g, 20);
        assert!(g.menu.is_none(), "the field again");
        press(&mut g, GbButton::Start);
        pump_menu(&mut g);
        menu_cursor_to(&mut g, "POKéMON");
        let mut pressing = InputState::new();
        pressing.begin_frame();
        pressing.press(GbButton::A);
        g.update(&pressing);
        let mut again = None;
        for _ in 0..90 {
            idle.begin_frame();
            g.update(&idle);
            let m = g.menu.as_ref().expect("the menu");
            if m.state == crate::battle::MenuState::Party {
                again = Some(m.party_age);
                break;
            }
        }
        assert_eq!(again, Some(0), "the page coming up again restarts the clock");
    }

    /// Start → POKéMON → A: the field's own party page with `mon`'s action
    /// window up (`MenuState::MonMenu`).
    fn open_mon_menu(g: &mut FireRedGame) {
        // A page may already be up from an earlier step of the same test (a
        // refusal leaves the party page standing): back out to the field first.
        for _ in 0..12 {
            if g.menu.is_none() {
                break;
            }
            press(g, GbButton::B);
        }
        press(g, GbButton::Start);
        pump_menu(g);
        menu_cursor_to(g, "POKéMON");
        press(g, GbButton::A); // POKéMON -> party page
        pump_menu_entry(g); // the page's own load + fade-in (M650)
        press(g, GbButton::A); // the mon's action window
        assert!(matches!(
            g.menu.as_ref().map(|m| m.state.clone()),
            Some(crate::battle::MenuState::MonMenu)
        ));
    }

    /// Walk that window's cursor to `label` and press A. Returns the page's
    /// message if the action left one up, `None` when the page closed (the
    /// action took over the field).
    fn pick_mon_row(g: &mut FireRedGame, label: &str) -> Option<String> {
        let rows = {
            let party: Vec<&firered_data::pokedex::Mon> = g.party.iter().collect();
            let menu = g.menu.as_ref().expect("the party page");
            menu.field_party_actions(&party)
        };
        let want = rows
            .iter()
            .position(|(l, _)| l == label)
            .unwrap_or_else(|| panic!("no {label} row in {rows:?}"));
        while g.menu.as_ref().map(|m| m.sub_cursor).unwrap_or(0) < want {
            press(g, GbButton::Down);
        }
        press(g, GbButton::A);
        g.menu.as_ref().map(|m| m.message.clone())
    }

    /// M567：对象在场与否由它自己的 `flag` 决定（原作 `TrySpawnObjectEvents`，
    /// src/event_object_movement.c:1792-1813）——把旗标置起来，那只就不在图上了；
    /// 清掉它（或换图重来）就回来。
    #[test]
    fn an_object_with_its_flag_up_is_off_the_map() {
        // M586：Cerulean Cave's `OnTransition` is data now
        // (`call_if_unset FLAG_FOUGHT_MEWTWO, …_ShowMewtwo` → `clearflag
        // FLAG_HIDE_MEWTWO`, CeruleanCave_B1F/scripts.inc:5-8), so the shape
        // the ROM gives is: the cave re-shows MEWTWO while the fight hasn't
        // happened — the *fought* flag is what ends him.
        let mut g = game_on("CeruleanCave_B1F", 7, 13);
        let mewtwo = |g: &FireRedGame| {
            on_field(g).any(|n| n.script == "CeruleanCave_B1F_EventScript_Mewtwo")
        };
        assert!(mewtwo(&g), "MEWTWO stands there on a fresh save");
        // The hide flag alone is undone by the map's own OnTransition.
        g.set_flag("FLAG_HIDE_MEWTWO");
        g.enter_map("CeruleanCave_B1F", 7, 13);
        assert!(
            mewtwo(&g),
            "OnTransition re-shows him until he has been fought"
        );
        // Beaten: the battle's aftermath leaves both flags up (the port's own
        // story-battle path does), and the map then leaves them alone.
        g.set_flag("FLAG_HIDE_MEWTWO");
        g.set_flag("FLAG_FOUGHT_MEWTWO");
        g.enter_map("CeruleanCave_B1F", 7, 13);
        assert!(!mewtwo(&g), "the fought flag keeps it off the map");
        // The flags ride the save: a reload keeps him away too.
        let save = g.to_save();
        let mut g2 = FireRedGame::new("CeruleanCave_B1F").unwrap();
        g2.load_save(&save);
        assert!(!mewtwo(&g2), "the saved flag keeps it away");
        // `clearflag` (what a fresh save has) puts him back.
        g2.clear_flag("FLAG_FOUGHT_MEWTWO");
        g2.enter_map("CeruleanCave_B1F", 7, 13);
        assert!(mewtwo(&g2));
    }

    /// M586：地图自己的脚本表（`<Map>_MapScripts::`）接进执行层——五个"立刻跑"
    /// 的 tag 在对应时刻跑（ON_LOAD 进图、ON_TRANSITION 进图且在对象出生之前、
    /// ON_RESUME 回野外），全部走同一张脚本表打交道。
    #[test]
    fn map_script_tags_run_at_their_own_moments() {
        use firered_data::object_scripts as os;
        // The tables are data: tag -> label, and the label's closure is the
        // same compiled form the object/trigger scripts use.
        assert_eq!(
            os::map_script_label("SilphCo_2F", "on_load"),
            Some("SilphCo_2F_OnLoad")
        );
        assert_eq!(
            os::map_script_label("VermilionCity", "on_frame"),
            Some("VermilionCity_OnFrame")
        );
        assert!(os::is_map_script_runnable("SilphCo_2F", "on_load"));
        assert!(os::is_map_script_runnable("VictoryRoad_1F", "on_load"));
        let (maps, compiled, runnable) = os::map_script_stats();
        assert!(maps > 150, "maps with a script table: {maps}");
        assert!(compiled >= maps, "compiled labels: {compiled}");
        assert!(runnable < compiled, "not every map script runs: {runnable}");

        // ON_LOAD (SeafoamIslands_B4F): `setvar NUM_BOULDERS_PRESENT, 0` +
        // one call per boulder still there (its two `call_if_unset` rows) —
        // `NUM_BOULDERS_PRESENT` is the map's own `.equ` for VAR_TEMP_2, so
        // the temp var the script leaves behind is the proof it ran.
        let mut g = game_on("SeafoamIslands_B4F", 5, 12);
        // Both boulders start hidden (the new-game flag set) — so the script
        // counts zero; clearing one flag and re-entering makes it count one,
        // which is the script's own `call_if_unset` per boulder.
        assert_eq!(g.vars.get("VAR_TEMP_2"), 2, "both boulders stand");
        g.set_flag("FLAG_HIDE_SEAFOAM_B4F_BOULDER_1");
        g.enter_map("SeafoamIslands_B4F", 5, 12);
        assert_eq!(g.vars.get("VAR_TEMP_2"), 1, "the data re-counts");
        g.set_flag("FLAG_HIDE_SEAFOAM_B4F_BOULDER_2");
        g.enter_map("SeafoamIslands_B4F", 5, 12);
        assert_eq!(g.vars.get("VAR_TEMP_2"), 0, "none standing");

        // ON_TRANSITION (MtMoon_B2F): the fossils show while the choice is
        // still open — and it runs *before* the spawn, which is why the
        // cleared flags take effect on the objects this very load.
        let fossils = |g: &FireRedGame| {
            on_field(g).any(|n| n.script.contains("Fossil"))
        };
        let mut g = game_on("MtMoon_B2F", 13, 8);
        assert!(fossils(&g), "both fossils stand on a fresh save");
        // Taking one hides both (what the port's own scene does): the map's
        // OnTransition leaves them hidden while `FLAG_GOT_FOSSIL_FROM_MT_MOON`
        // is up …
        g.set_flag("FLAG_HIDE_DOME_FOSSIL");
        g.set_flag("FLAG_HIDE_HELIX_FOSSIL");
        g.set_flag("FLAG_GOT_FOSSIL_FROM_MT_MOON");
        g.enter_map("MtMoon_B2F", 13, 8);
        assert!(!fossils(&g), "taken: the OnTransition leaves them hidden");
        // … and shows them again the moment that flag is down (its own
        // `clearflag FLAG_HIDE_DOME_FOSSIL` / `…_HELIX_FOSSIL`).
        g.clear_flag("FLAG_GOT_FOSSIL_FROM_MT_MOON");
        g.enter_map("MtMoon_B2F", 13, 8);
        assert!(fossils(&g), "the map's own OnTransition shows them again");
    }

    /// M586：`ON_FRAME_TABLE`——每帧查一次变量比较表
    /// （`MapHeaderCheckScriptTable`，src/script.c:407-432），命中就跑、跑完
    /// 才把野外交回来；没命中（值不等/表尾）就不动。
    #[test]
    fn studio_map_callback_overrides_dispatch_and_disable() {
        fn configure(g:&mut FireRedGame,callbacks:serde_json::Value) {
            let w=g.map.map_width();let h=g.map.map_height();
            let blocks=(0..h).flat_map(|y|(0..w).map(move|x|(x,y))).map(|(x,y)|g.map.block_at(x as i32,y as i32)).collect::<Vec<_>>();
            let layout:firered_data::maps::PreviewLayout=serde_json::from_value(serde_json::json!({
                "width":w,"height":h,"blocks":blocks,"settings":{
                    "callbacks":callbacks,"map_type":"MAP_TYPE_TOWN","battle_scene":"MAP_BATTLE_SCENE_NORMAL",
                    "music":"MUS_NONE","default_music":"MUS_NONE","allow_running":true,"allow_cycling":true,"weather":0,"battle_weather":"none"
                }
            })).unwrap();
            g.map=g.map.with_preview_layout(&layout).unwrap();
        }
        let mut g=game_on("PalletTown",8,8);
        let script="Route16_NorthEntrance_1F_OnTransition";
        g.set_flag("FLAG_GOT_BICYCLE");
        for tag in ["on_transition","on_load","on_resume","on_return_to_field"] {
            configure(&mut g,serde_json::json!({tag:script}));
            g.vars.set("VAR_TEMP_1",0);g.set_flag("FLAG_SYS_ON_CYCLING_ROAD");
            assert!(g.run_map_script_now("PalletTown",tag));
            assert_eq!(g.var_value("VAR_TEMP_1"),1);assert!(!g.has_flag("FLAG_SYS_ON_CYCLING_ROAD"));
            configure(&mut g,serde_json::json!({tag:null}));
            g.vars.set("VAR_TEMP_1",0);
            assert!(g.run_map_script_now("PalletTown",tag));assert_eq!(g.var_value("VAR_TEMP_1"),0);
        }
        for tag in ["on_frame","on_warp_into_map"] {
            configure(&mut g,serde_json::json!({tag:[{"var":"VAR_TEMP_3","value":5,"script":script}]}));
            g.vars.set("VAR_TEMP_3",4);g.vars.set("VAR_TEMP_1",0);
            assert_eq!(g.run_configured_map_conditions(tag),Some(false));
            g.vars.set("VAR_TEMP_3",5);
            let result=if tag=="on_frame"{g.try_run_on_frame_map_script()}else{g.run_map_warp_into_table("PalletTown")};
            assert!(result);assert_eq!(g.var_value("VAR_TEMP_1"),1);
            configure(&mut g,serde_json::json!({tag:[]}));
            assert_eq!(g.run_configured_map_conditions(tag),Some(false));
        }
        configure(&mut g,serde_json::json!({}));
        assert!(g.map.instance_callback("on_transition").is_none());
        assert_eq!(g.run_configured_map_conditions("on_frame"),None);
    }

    #[test]
    fn on_frame_table_rows_fire_on_the_var_match() {
        // One Island's own row: `VAR_MAP_SCENE_ONE_ISLAND_HARBOR == 2` is
        // "Bill just stepped off the ferry" — the scene walks the pair to the
        // Pokémon Center, warps in, and leaves the var at 3
        // (`OneIsland_EventScript_EnterOneIslandFirstTime`).
        let mut g = game_on("OneIsland", 12, 12);
        idle_frames(&mut g, 4);
        assert!(
            g.script_run.is_none(),
            "no row matches while the scene var reads 0"
        );
        g.vars.set("VAR_MAP_SCENE_ONE_ISLAND_HARBOR", 2);
        idle_frames(&mut g, 1);
        assert_eq!(
            g.script_run
                .as_ref()
                .and_then(|r| r.frames.first())
                .map(|(l, _)| l.as_str()),
            Some("OneIsland_EventScript_EnterOneIslandFirstTime"),
            "the matching row took over (the run's entry is the row's target)"
        );
        // The script owns the field while it runs — the player does not answer
        // to input, and the row does not fire a second time. The only thing
        // that moves the player here is the scene's own `applymovement`
        // (its first statement walks them out of the harbor, M748): holding
        // Right never takes them right.
        let start = g.actor.tile();
        for _ in 0..6 {
            press(&mut g, GbButton::Right);
        }
        let now = g.actor.tile();
        assert!(
            now.0 <= start.0,
            "the field's input never walks the player right: {start:?} -> {now:?}"
        );
        let player_slot = g.object_slot_for(ObjectSlotOwner::Player).unwrap();
        assert_eq!(g.native_movement_registered_finished(Some(player_slot)), Some(false), "the scene's actual Task50 movement is in flight");
        assert_eq!(g.object_held[player_slot], Some(HeldMovement::Running));
        assert_eq!(
            g.script_run.as_ref().map(|r| r.label.as_str()),
            Some("OneIsland_OnFrame"),
            "still the same run (the table label is the root)"
        );
        // Page out this row's run. The Center has its own ON_FRAME scene
        // (MeetCelioScene); once ownership transfers, further A presses may
        // finish that scene and interact with Bill. Neither belongs to the
        // harbor row checked here (OneIsland/scripts.inc:9-39).
        let harbor_running = |g: &FireRedGame| g.script_run.as_ref()
            .is_some_and(|r| r.label == "OneIsland_OnFrame");
        for _ in 0..900 {
            if !harbor_running(&g)
                && g.map.name() == "OneIsland_PokemonCenter_1F"
                && g.vars.get("VAR_MAP_SCENE_ONE_ISLAND_HARBOR") == 3
            {
                break;
            }
            press(&mut g, GbButton::A);
        }
        assert!(!harbor_running(&g), "the harbor scene finished: map={}, harbor={}, run={:?}, movements={}",
            g.map.name(), g.vars.get("VAR_MAP_SCENE_ONE_ISLAND_HARBOR"),
            g.script_run.as_ref().map(|r| (&r.label, &r.frames, &r.wait)), native_observer_registration_count(&g));
        assert_eq!(g.vars.get("VAR_MAP_SCENE_ONE_ISLAND_HARBOR"), 3, "the var moved on");
        assert_eq!(
            g.map.name(),
            "OneIsland_PokemonCenter_1F",
            "the scene's own `warp` ran"
        );
        idle_frames(&mut g, 4);
        assert!(!harbor_running(&g), "the harbor row did not restart in the Center");
        assert_eq!(g.vars.get("VAR_MAP_SCENE_ONE_ISLAND_HARBOR"), 3);
    }

    /// M586：两张真图的行为完全由数据驱动（手写的那两段已删掉）——
    /// Silph Co 的 9 张图（`OnLoad` 关/开门）与胜利之路的 3 张图
    /// （`OnLoad` 立/撤岩石路障）。
    #[test]
    fn silph_doors_and_victory_road_barriers_are_data_driven() {
        use firered_data::object_scripts as os;
        // SilphCo_2F's own OnLoad: `call_if_unset FLAG_SILPH_2F_DOOR_1, …`.
        let mut g = game_on("SilphCo_2F", 5, 10);
        assert!(g.map.is_blocked(5, 8), "the door stands closed");
        g.set_flag("FLAG_SILPH_2F_DOOR_1");
        g.enter_map("SilphCo_2F", 5, 10);
        assert!(!g.map.is_blocked(5, 8), "the map script opened it");
        let silph = [
            "SilphCo_2F", "SilphCo_3F", "SilphCo_4F", "SilphCo_5F", "SilphCo_6F",
            "SilphCo_7F", "SilphCo_8F", "SilphCo_9F", "SilphCo_10F", "SilphCo_11F",
        ];
        let with_onload = silph
            .iter()
            .filter(|m| os::is_map_script_runnable(m, "on_load"))
            .count();
        assert_eq!(with_onload, 10, "every Silph floor runs its own OnLoad");
        // VictoryRoad_1F: `call_if_ne VAR_MAP_SCENE_VICTORY_ROAD_1F, 100, …
        // SetRockBarrier`.
        let mut g = game_on("VictoryRoad_1F", 20, 16);
        assert!(g.map.is_blocked(12, 14), "the barrier is up");
        g.vars.set("VAR_MAP_SCENE_VICTORY_ROAD_1F", 100);
        g.enter_map("VictoryRoad_1F", 20, 16);
        assert!(
            !g.map.is_blocked(12, 14) && !g.map.is_blocked(12, 15),
            "pressed: the OnLoad leaves the way open"
        );
    }

    /// M586：`ON_RESUME` 的时刻是"回到野外"——`RunOnResumeMapScript` 由野外的
    /// resume 调用（src/overworld.c:2122/:2447；端口在战斗收尾后叫它），传说
    /// 宝可梦的静态个体就是这么被脚本撤掉的。
    #[test]
    fn native_mewtwo_capture_has_no_invented_field_notice() {
        let c=STATIC_ORIGINAL_CASES[0];
        let mut g=static_original_fixture(c,false,false);
        static_original_begin(&mut g,c,false);static_original_capture(&mut g);
        assert_eq!(g.bag.count("MASTER_BALL"), 0);
        assert!(g.party.iter().any(|m| m.species == "MEWTWO" && m.level == 70));
        assert_eq!(g.flags.get("FLAG_FOUGHT_MEWTWO"), Some(true));
        assert!(!on_field(&g).any(|n| n.script == "CeruleanCave_B1F_EventScript_Mewtwo"));
        assert_eq!(g.notice, None,
            "the native caught branch sets FOUGHT_MEWTWO and releases without an added HUD notice");
    }

    #[test]
    fn native_last_talked_survives_ownerless_static_resume() {
        for (map,x,y,script,outcome) in [
            ("Route12",14,69,"Route12_EventScript_Snorlax",1),
            ("Route16",31,14,"Route16_EventScript_Snorlax",1),
            ("CeruleanCave_B1F",7,13,"CeruleanCave_B1F_EventScript_Mewtwo",7),
        ] {
            let mut g=game_on(map,x,y);
            let idx=g.npcs.iter().position(|n|n.script==script).unwrap();
            let local_id=g.npcs[idx].local_id_num;
            assert!(local_id>0);
            g.vars.set("VAR_LAST_TALKED",local_id);
            assert!(g.last_talked_object.is_none());
            assert_eq!(g.script_handle("VAR_LAST_TALKED",None),local_id.to_string());
            if let Some(other)=g.npcs.iter().position(|n|n.script!=script) {
                assert_eq!(g.script_handle("VAR_LAST_TALKED",Some(other)),local_id.to_string(), "native variable overrides stale owner");
            }
            g.set_flag("FLAG_SYS_SPECIAL_WILD_BATTLE");
            g.battle_outcome=outcome;
            assert!(g.run_map_script_now(map,"on_resume"));
            assert!(!g.npcs[idx].active && g.npcs[idx].hidden, "ownerless {map} callback removes selected static mon");
        }
    }

    #[test]
    fn on_resume_removes_the_caught_static_legendary() {
        let mut g = game_on("CeruleanCave_B1F", 7, 13);
        let mewtwo = |g: &FireRedGame| {
            on_field(g).any(|n| n.script == "CeruleanCave_B1F_EventScript_Mewtwo")
        };
        assert!(mewtwo(&g), "MEWTWO stands there");
        // `CeruleanCave_B1F_OnResume`: `call_if_set FLAG_SYS_SPECIAL_WILD_BATTLE,
        // …_TryRemoveMewtwo`, and that label only removes him when the battle
        // ended in a *catch* (`specialvar VAR_RESULT, GetBattleOutcome` /
        // `goto_if_ne VAR_RESULT, B_OUTCOME_CAUGHT, EventScript_Return`).
        g.set_flag("FLAG_SYS_SPECIAL_WILD_BATTLE");
        // The label's own `specialvar VAR_RESULT, GetBattleOutcome` reads the
        // *battle's* outcome, not a var written by hand — and its
        // `removeobject VAR_LAST_TALKED` removes the object the interaction
        // came from, which is the owner the run carries (the ROM keeps the
        // same id in VAR_LAST_TALKED).
        g.battle_outcome = 7; // B_OUTCOME_CAUGHT
        let idx = g
            .npcs
            .iter()
            .position(|n| n.script == "CeruleanCave_B1F_EventScript_Mewtwo")
            .expect("the static MEWTWO");
        assert!(
            g.start_script("CeruleanCave_B1F_OnResume", Some(idx)),
            "the map's own OnResume runs"
        );
        assert!(!mewtwo(&g), "the caught MEWTWO is gone");
        // A win (not a catch) leaves him: the script's own guard.
        let mut g = game_on("CeruleanCave_B1F", 7, 13);
        g.set_flag("FLAG_SYS_SPECIAL_WILD_BATTLE");
        g.battle_outcome = 1; // B_OUTCOME_WON
        let idx = g
            .npcs
            .iter()
            .position(|n| n.script == "CeruleanCave_B1F_EventScript_Mewtwo")
            .expect("the static MEWTWO");
        g.start_script("CeruleanCave_B1F_OnResume", Some(idx));
        assert!(mewtwo(&g), "only a catch removes him");
    }

    /// M567：TEMP 旗标随每次换图清零（`ClearTempFieldEventData`，
    /// src/event_data.c:49-56），因此 HM 障碍会重新长出来，而存档里的旗标不受影响。
    #[test]
    fn temp_flags_clear_with_every_map_load() {
        let mut g = game_on("CeruleanCity", 26, 33);
        g.set_flag("FLAG_TEMP_13"); // the cut tree at (26,32)
        g.set_flag("FLAG_SYS_SPECIAL_WILD_BATTLE"); // cleared with the temp block
        g.set_flag("FLAG_HIDE_MEWTWO"); // save-block: stays
        g.enter_map("CeruleanCity", 26, 33);
        assert_eq!(g.flags.get("FLAG_TEMP_13"), Some(false), "temp flag wiped");
        assert_eq!(
            g.flags.get("FLAG_SYS_SPECIAL_WILD_BATTLE"),
            Some(false),
            "the five system flags go with it"
        );
        assert_eq!(g.flags.get("FLAG_HIDE_MEWTWO"), Some(true), "save-block flag stays");
        assert!(
            on_field(&g).any(|n| n.is_cut_tree && n.tile() == (26, 32)),
            "the tree is back"
        );
    }

    /// M567：南缘障碍特例（`TemplateIsObstacleAndVisibleFromConnectingMap` +
    /// `SetHideObstacleFlag`，src/event_object_movement.c:1428-1471）——从地图
    /// **南缘**走进来（连接路）时，贴着那一条边的障碍不生成，并把它自己的
    /// `FLAG_TEMP_1x` 立起来；传送/传送门进来（或从别的边）照旧生成。
    #[test]
    fn an_obstacle_on_the_edge_you_walk_in_through_does_not_spawn() {
        let spawned = |entry: (i32, i32), from_connection: bool| {
            let g = game_on("CeladonCity", entry.0, entry.1);
            let state = SpawnState {
                defeated: &[],
                picked: &[],
                flags: &firered_data::flags::FlagSet::new(),
                story_flags: &[],
                vars: &firered_data::vars::VarStore::new(),
                national_dex_magic: 0,
                boulders: &[],
                hof_clears: 0,
                entry,
                from_connection,
                map_size: (48, 40),
                outdoor: true,
                template_writes: &[],
            native_templates: None,
            registry: None,
            };
            let (_, npcs, parked) = FireRedGame::spawn_npcs("CeladonCity", &g.events, &state, None);
            let tree = npcs
                .iter()
                .any(|n| !n.hidden && n.is_cut_tree && n.tile() == (40, 35));
            (tree, parked)
        };
        // The tree at (40,35) sits in the south band (height 40).
        let (tree, parked) = spawned((20, 39), false);
        assert!(tree, "a warp entry leaves the obstacle alone");
        assert!(parked.is_empty(), "nothing parked");
        let (tree, parked) = spawned((20, 10), true);
        assert!(tree, "an entry from another edge leaves it alone");
        let (tree, parked) = spawned((20, 39), true);
        assert!(!tree, "walking in from the south parks the south-edge obstacle");
        assert_eq!(parked, vec!["FLAG_TEMP_13".to_string()], "its own flag went up");
    }

    /// M567：`addobject` 不看旗标（`TrySpawnObjectEvent`，
    /// src/event_object_movement.c:1653-1662）——脚本里的宝物小偷就是这样上场的，
    /// 哪怕他的 `FLAG_HIDE_DOTTED_HOLE_SCIENTIST` 已经置起来。
    #[test]
    fn addobject_forces_an_object_out_despite_its_flag() {
        let mut g = game_on("SixIsland_DottedHole_SapphireRoom", 3, 3);
        g.set_flag("FLAG_HIDE_DOTTED_HOLE_SCIENTIST");
        g.enter_map("SixIsland_DottedHole_SapphireRoom", 3, 3);
        let thief = |g: &FireRedGame| {
            g.npcs
                .iter()
                .position(|n| n.local_id.as_deref() == Some("LOCALID_DOTTED_HOLE_THIEF"))
                .map(|i| g.npcs[i].hidden)
        };
        assert_eq!(thief(&g), Some(true), "the template waits off the field");
        assert!(
            g.npcs
                .iter()
                .find(|n| n.local_id.as_deref() == Some("LOCALID_DOTTED_HOLE_THIEF"))
                .is_some_and(|n| n.hidden),
            "and it is not on the field yet"
        );
        g.add_object("LOCALID_DOTTED_HOLE_THIEF");
        assert!(
            g.npcs
                .iter()
                .find(|n| n.local_id.as_deref() == Some("LOCALID_DOTTED_HOLE_THIEF"))
                .is_some_and(|n| !n.hidden),
            "`addobject` brings it out with its flag still up"
        );
        assert_eq!(g.flags.get("FLAG_HIDE_DOTTED_HOLE_SCIENTIST"), Some(true));
    }

    /// M567：`removeobject` 既把人拿走，也把他的对象旗标立起来
    /// （`RemoveObjectEventByLocalIdAndMap`，src/event_object_movement.c:1518-
    /// 1526）——所以是一次"永别"，换图也不会回来；格子同时空出来。
    #[test]
    fn removeobject_takes_the_object_and_its_tile_out() {
        let mut g = game_on("MtMoon_B2F", 13, 9);
        let tile = (13, 11);
        assert!(on_field(&g).any(|n| n.tile() == tile), "MIGUEL stands there");
        g.remove_object("LOCALID_MIGUEL");
        assert!(!on_field(&g).any(|n| n.tile() == tile), "he is gone");
        assert_eq!(g.flags.get("FLAG_HIDE_MIGUEL"), None, "his template carries no flag");
        // A template *with* a flag leaves it behind.
        let mut g = game_on("CeruleanCave_B1F", 7, 13);
        g.remove_object("CeruleanCave_B1F_EventScript_Mewtwo");
        assert_eq!(g.flags.get("FLAG_HIDE_MEWTWO"), Some(true));
        // The tile is walkable now that nothing stands on it.
        let mut g = game_on("MtMoon_B2F", 13, 12);
        assert!(on_field(&g).any(|n| n.tile() == tile));
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.actor.tile(), (13, 12), "an occupied NPC tile blocks");
        settle_bump(&mut g);
        g.remove_object("LOCALID_MIGUEL");
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.actor.tile(), (13, 11), "and the tile is free once he is gone");
    }

    /// M567：`setflag` / `clearflag` 走数值旗标层，同时把名字写进 `story_flags`
    /// 这份可读镜像；反过来，旧存档里的 `hidden:FLAG_*` 标记也读作"该旗标已置
    /// 位"——同一份状态，两种写法，不是两套系统。
    #[test]
    fn flags_round_trip_between_the_layers() {
        let mut g = game_on("PalletTown", 8, 9);
        g.set_flag("FLAG_HIDE_MEWTWO");
        assert_eq!(g.flags.get("FLAG_HIDE_MEWTWO"), Some(true));
        assert!(g.story_flags.iter().any(|f| f == "FLAG_HIDE_MEWTWO"), "mirrored");
        assert!(g.has_flag("FLAG_HIDE_MEWTWO"));
        g.clear_flag("FLAG_HIDE_MEWTWO");
        assert_eq!(g.flags.get("FLAG_HIDE_MEWTWO"), Some(false));
        assert!(!g.story_flags.iter().any(|f| f == "FLAG_HIDE_MEWTWO"), "mirror gone");
        assert!(!g.has_flag("FLAG_HIDE_MEWTWO"));
        // An old save's marker spelling counts as the same flag.
        g.story_flags.push("hidden:FLAG_HIDE_MEWTWO".into());
        assert!(g.has_flag("FLAG_HIDE_MEWTWO"), "legacy marker reads as set");
        // …and a `setflag` for the same name folds the marker away.
        g.set_flag("FLAG_HIDE_MEWTWO");
        assert!(
            !g.story_flags.iter().any(|f| f == "hidden:FLAG_HIDE_MEWTWO"),
            "one spelling of one state"
        );
        assert!(g.has_flag("hidden:FLAG_HIDE_MEWTWO"), "the prefix still resolves");
    }

    /// M568：`finditem` 的语义就是"发道具 + 置**该对象自己的**旗标"
    /// （asm/macros/event.inc:1793-1799 的注释、`Std_FindItem`），所以球在场与否
    /// 由旗标规则决定；旧存档里按脚本 label 记的 `picked_items` 照旧认。
    #[test]
    fn an_item_ball_raises_its_own_flag() {
        let mut g = game_on("MtMoon_1F", 4, 14);
        let ball = g
            .npcs
            .iter()
            .position(|n| n.item.as_deref() == Some("PARALYZE_HEAL"))
            .expect("the ball is on the map");
        let tile = g.npcs[ball].tile();
        let flag = g.npcs[ball].object_flag.clone().expect("the ball's own flag");
        let before = g.bag.count("PARALYZE_HEAL");
        g.pick_up_item(ball, "PARALYZE_HEAL");
        assert_eq!(g.bag.count("PARALYZE_HEAL"), before + 1);
        assert_eq!(
            g.flags.get(&flag),
            Some(true),
            "the ball's own flag is the pickup record: {flag}"
        );
        // It does not come back, and it rides the save.
        let save = g.to_save();
        assert!(!save.picked_items.iter().any(|s| s.contains("ParalyzeHeal")), "not written");
        let mut g2 = FireRedGame::new("MtMoon_1F").unwrap();
        g2.load_save(&save);
        assert!(!on_field(&g2).any(|n| n.tile() == tile), "the ball stays gone");
        // A save from before M568 (script list) still hides it.
        let mut g3 = game_on("MtMoon_1F", 4, 14);
        g3.picked_items.push("MtMoon_1F_EventScript_ItemParalyzeHeal".into());
        g3.enter_map("MtMoon_1F", 4, 14);
        assert!(!on_field(&g3).any(|n| n.tile() == tile), "the old record still counts");
    }

    /// M568：打过的训练家留在场上；再对话时脚本走
    /// `EventScript_NoTrainerBattle` 那一支（跳过战斗、从下一条继续，M566 的执行器
    /// 语义），所以既不重开战、也不是没反应。
    #[test]
    fn a_beaten_trainer_stays_and_talks_past_the_battle() {
        const GRUNT: &str = "CeladonCity_GameCorner_EventScript_RocketGrunt";
        let mut g = game_on("CeladonCity_GameCorner", 11, 3);
        assert!(
            on_field(&g).any(|n| n.script == GRUNT),
            "the grunt is at his post"
        );
        g.defeated_trainers.push("TEAM_ROCKET_GRUNT_7".into());
        g.enter_map("CeladonCity_GameCorner", 11, 3);
        assert!(on_field(&g).any(|n| n.script == GRUNT), "he stays after the loss");
        // Talking runs the script: `trainerbattle_single` sees the defeat and
        // walks on to the line after it, with no second battle.
        let owner = g.npcs.iter().position(|n| n.script == GRUNT);
        assert!(g.start_object_script(GRUNT, owner));
        settle_script_opening(&mut g);
        assert!(g.battle.is_none(), "no second battle");
        assert!(!field082_read_text(&mut g, "beaten trainer post-battle text").is_empty(),
            "the script's own post-battle line shows"
        );
        assert!(g.battle.is_none(), "waiting for the printer cannot restart the battle");
    }

    /// M568：新游戏把原作 `EventScript_ResetAllMapFlags` 的 **49** 条全置起来
    /// （`src/new_game.c:149`）。
    #[test]
    fn a_fresh_save_sets_every_new_game_flag() {
        let g = FireRedGame::new("PalletTown_PlayersHouse_2F").unwrap();
        let list = firered_data::flags::Flags::shared().new_game_set();
        assert_eq!(list.len(), 49, "the extracted list");
        let missing: Vec<&str> = list
            .iter()
            .copied()
            .filter(|f| g.flags.get(f) != Some(true))
            .collect();
        assert!(missing.is_empty(), "still down: {missing:?}");
        // …and the status of their objects is decided by exactly those flags.
        assert_eq!(g.flags.get("FLAG_HIDE_OAK_IN_PALLET_TOWN"), Some(true));
    }

    /// Oak's lab entry reveals him, but entering Icefall Cave cannot complete
    /// Lorelei's battle scene or move her home ahead of its final dialogue.
    #[test]
    fn walking_into_the_room_reveals_its_objects() {
        let mut g = game_on("PalletTown", 8, 9);
        assert_eq!(g.flags.get("FLAG_HIDE_OAK_IN_HIS_LAB"), Some(true), "he waits");
        g.enter_map("PalletTown_ProfessorOaksLab", 6, 4);
        assert_eq!(g.flags.get("FLAG_HIDE_OAK_IN_HIS_LAB"), Some(false), "revealed");
        assert!(
            on_field(&g).any(|n| n.script == "PalletTown_ProfessorOaksLab_EventScript_ProfOak"),
            "OAK is at his desk"
        );

        let mut g = game_on("FourIsland", 20, 20);
        assert_eq!(g.flags.get("FLAG_HIDE_LORELEI_IN_HER_HOUSE"), Some(true));
        g.enter_map("FourIsland_IcefallCave_Back", 20, 10);
        assert!(!g.has_flag("FLAG_HIDE_RUIN_VALLEY_SCIENTIST"));
        assert_eq!(g.vars.get("VAR_MAP_SCENE_ICEFALL_CAVE_BACK"), 0);
        g.enter_map("FourIsland_LoreleisHouse", 7, 5);
        assert!(
            !on_field(&g).any(|n| n.script == "FourIsland_LoreleisHouse_EventScript_Lorelei"),
            "entering the cave cannot send LORELEI home"
        );
    }

    /// M574：字符串缓冲族（`gStringVar1..3`，src/scrcmd.c:1588-1704）——四条各一，
    /// 并且 `{STR_VAR_n}` 真的替换进屏幕文本。
    #[test]
    fn the_string_buffers_fill_from_their_own_tables() {
        let mut g = game_on("Route22", 5, 5);
        g.party.clear();
        let mut char = firered_data::Mon::new(&g.pokedex, "CHARMANDER", 5, &["SCRATCH"]);
        char.nickname = "LIZZY".into();
        g.party.push(char);
        g.vars.set("VAR_0x8004", 42);

        let fill = |g: &mut FireRedGame, cmd: &str, args: &[&str]| {
            g.run_buffer_command(cmd, args);
        };
        // Species: the macro's `SPECIES_*` constant, and a var holding an id.
        fill(&mut g, "bufferspeciesname", &["STR_VAR_1", "SPECIES_PIKACHU"]);
        assert_eq!(g.script_strings[0], "PIKACHU");
        g.vars.set("VAR_0x8004", g.pokedex.national_no("BULBASAUR").unwrap());
        fill(&mut g, "bufferspeciesname", &["STR_VAR_1", "VAR_0x8004"]);
        assert_eq!(g.script_strings[0], "BULBASAUR");
        // Item: a constant and a badge-style standard string.
        fill(&mut g, "bufferitemname", &["STR_VAR_1", "ITEM_POTION"]);
        assert_eq!(g.script_strings[0], "POTION");
        fill(&mut g, "bufferstdstring", &["STR_VAR_2", "STDSTRING_BOULDER_BADGE"]);
        assert_eq!(g.script_strings[1], "BOULDERBADGE");
        fill(&mut g, "bufferstdstring", &["STR_VAR_2", "15"]);
        assert_eq!(g.script_strings[1], "BOULDERBADGE", "the numeric index works too");
        // Number: plain left-aligned decimal.
        fill(&mut g, "buffernumberstring", &["STR_VAR_3", "VAR_0x8004"]);
        assert_eq!(g.script_strings[2], "1", "BULBASAUR's id");
        g.vars.set("VAR_0x8004", 1234);
        fill(&mut g, "buffernumberstring", &["STR_VAR_3", "VAR_0x8004"]);
        assert_eq!(g.script_strings[2], "1234");
        // Move (`ScrCmd_buffermovename`, M858): the ROM's own spelling goes
        // into the string var, so a script line that prints `{STR_VAR_n}`
        // shows "TAIL WHIP" rather than the identifier's run-together form.
        fill(&mut g, "buffermovename", &["STR_VAR_1", "MOVE_TAIL_WHIP"]);
        assert_eq!(g.script_strings[0], "TAIL WHIP");
        fill(&mut g, "buffermovename", &["STR_VAR_1", "MOVE_DOUBLE_EDGE"]);
        assert_eq!(g.script_strings[0], "DOUBLE-EDGE");
        // Party nickname (`GetMonNickname`).
        fill(&mut g, "bufferpartymonnick", &["STR_VAR_1", "0"]);
        assert_eq!(g.script_strings[0], "LIZZY");
        // …and the printer expands them, alongside {PLAYER}.
        g.player_name = "RED".into();
        let text = g.expand_text("{STR_VAR_1} and {STR_VAR_2}: {STR_VAR_3} — {PLAYER}!");
        assert_eq!(text, "LIZZY and BOULDERBADGE: 1234 — RED!");
    }

    /// M574：`bufferstdstring` 到屏幕的整条路——Route 22 北闸门的徽章守卫脚本
    /// （`bufferstdstring STR_VAR_1, STDSTRING_BOULDER_BADGE` + `message`）现在由
    /// 执行器接管，屏上的那句话带着徽章名。
    #[test]
    fn a_badge_guard_prints_the_badges_name() {
        const GUARD: &str = "Route22_NorthEntrance_EventScript_BoulderBadgeGuard";
        let mut g = game_on("Route22_NorthEntrance", 4, 9);
        assert!(g.start_object_script(GUARD, None));
        settle_script_opening(&mut g);
        assert_eq!(g.vars.get("VAR_TEMP_1"), 1, "the guard sets the badge tier");
        let text = field082_registered_text(&g).unwrap_or_default();
        assert!(text.contains("BOULDERBADGE"), "the buffered name is on screen: {text}");
    }

    /// M688：`fadeoutbgm` 是**阻塞**命令（`SetupNativeScript(ctx,
    /// IsBGMPausedOrStopped)`，src/scrcmd.c:956-968）：BGM 按
    /// `FadeOutBGMTemporarily(4 * speed)` 淡出（64 单位的音量 16 步、每步
    /// `4 * speed` 帧），脚本一直等到玩家暂停。Pewter 宝可梦中心的胖丁就是
    /// 这条脚本：淡出 64 帧 → 唱自己的歌 → 455 帧 → 回到中心曲。
    #[test]
    fn teleport_task_preserves_coordinates_and_steps_while_spinning_and_rising() {
        for facing in [Direction::Down,Direction::Up,Direction::Left,Direction::Right] {
            let mut g=game_on("Route1",10,6);g.enter_map("Route1",10,6);g.actor.set_facing(facing);
            g.last_heal_warp=firered_data::heal_locations::LastHealWarp::from_legacy(Some(&("CeruleanCity".into(),0,0)));
            g.start_teleport_task();
            let slot=g.object_slot_for(ObjectSlotOwner::Player).unwrap();
            let coords=g.object_coordinates[slot];let steps=g.total_steps;
            let camera=g.camera.position;let mut turns=0;let mut rise=false;let mut last=facing;
            for _ in 0..180 {
                g.update(&InputState::new());
                if g.actor.facing()!=last {turns+=1;last=g.actor.facing();}
                if g.teleport_task.as_ref().is_some_and(|t|t.stage==TeleportStage::WaitForWarp) {break;}
                assert_eq!(g.map.name(),"Route1");assert_eq!(g.actor.tile(),(10,6));
                assert_eq!(g.object_coordinates[slot],coords,"Sprite y is not object movement");
                assert_eq!(g.total_steps,steps);assert_eq!(g.camera.position,camera);
                if g.player_sprite_y_offset< -8 {rise=true;assert_eq!(g.object_priority(ObjectSlotOwner::Player),1);}
            }
            assert!(turns>=8 && rise,"both native spin and ascent must execute");
            assert_eq!(g.map.name(),"Route1");assert_eq!(g.actor.tile(),(10,6));
            assert!(g.screen_fade.is_some());assert!(g.script_lock);
            assert_eq!(g.player_sprite_y_offset,-168);
            assert!(g.object_slots.into_iter().flatten().filter(|o|!matches!(o,ObjectSlotOwner::Player))
                .all(|o|g.object_frozen(o)),"non-held NPCs freeze");
        }
    }

    #[test]
    fn teleport_task_waits_for_both_fade_and_music_then_hides_until_weather_ready() {
        let mut g=game_on("Route1",10,6);g.enter_map("Route1",10,6);
        g.last_heal_warp=firered_data::heal_locations::LastHealWarp::from_legacy(Some(&("CeruleanCity".into(),0,0)));
        g.start_teleport_task();
        for _ in 0..180 {g.update(&InputState::new());if g.teleport_task.as_ref().unwrap().stage==TeleportStage::WaitForWarp {break;}}
        assert_eq!(g.map.name(),"Route1");
        g.sfx.bgm(firered_data::sfx::MUS_EVOLUTION);g.sfx.fade_out_map_music(0);
        for _ in 0..80 {g.update(&InputState::new());}
        assert!(g.screen_fade.is_none());assert_eq!(g.map.name(),"Route1");
        assert!(!g.sfx.map_music_stopped());
        g.sfx.bgm(firered_data::sfx::MUS_DUMMY);
        g.update(&InputState::new());
        assert_eq!(g.map.name(),"CeruleanCity");assert_eq!(g.actor.tile(),(22,20));
        assert_eq!(g.location_warp_id,-1);assert_eq!(g.warp_destination,g.last_heal_warp);
        let slot=g.object_slot_for(ObjectSlotOwner::Player).unwrap();
        assert!(g.object_invisible[slot] && g.object_sprite_invisible[slot]);
        assert_eq!(g.teleport_task.as_ref().unwrap().stage,TeleportStage::ArrivalWeather);
        assert_eq!(g.player_sprite_y_offset,0);assert_eq!(g.player_jump_z,0);
        let coords=g.object_coordinates[slot];let steps=g.total_steps;
        let mut weather_waited_after_palette=false;let mut weather_ready_hidden=false;
        for _ in 0..100 {
            if g.teleport_task.as_ref().unwrap().stage==TeleportStage::Arrival {break;}
            if g.screen_fade.is_none() && g.teleport_weather_palette_state==1 {
                weather_waited_after_palette=true;assert!(g.object_invisible[slot]);
            }
            if g.teleport_weather_palette_state==0 {
                weather_ready_hidden=true;assert!(g.object_invisible[slot]);
            }
            g.update(&InputState::new());
        }
        assert!(weather_waited_after_palette && weather_ready_hidden,"weather priority80 observes palette after task priority0, before next palette update");
        assert!(!g.object_invisible[slot]);assert!(g.player_jump_z<0);
        assert_eq!(g.teleport_task.as_ref().unwrap().phase.direction,1,"arrival faces SOUTH");
        let mut near_ground=false;
        for _ in 0..200 {
            g.update(&InputState::new());
            assert_eq!(g.actor.tile(),(22,20));assert_eq!(g.object_coordinates[slot],coords);
            assert_eq!(g.total_steps,steps);
            if g.player_jump_z>=-8 {near_ground=true;}
            if g.teleport_task.is_none() {break;}
        }
        assert!(near_ground && g.teleport_task.is_none());
        assert_eq!(g.player_sprite_y_offset,0);assert_eq!(g.player_jump_z,0);
        assert!(!g.script_lock && !g.camera_locked);
        assert!(g.object_slots.into_iter().flatten().all(|o|!g.object_frozen(o)));
        assert_eq!(g.actor.facing(),Direction::Down,"native mode1 comparison controls final spin");
        let save=g.to_save();let mut loaded=FireRedGame::new(&save.map).unwrap();loaded.load_save(&save);
        assert!(loaded.teleport_task.is_none());assert_eq!(loaded.actor.tile(),(22,20));
        assert_eq!(loaded.player_sprite_y_offset,0);assert_eq!(loaded.player_jump_z,0);
        press(&mut g,GbButton::Down);pump_frames(&mut g,20);
        assert_ne!(g.actor.tile(),(22,20),"field input resumes after task destruction");
    }

    #[test]
    fn teleport_task_departure_matches_original_cpu_on_every_callback() {
        for (direction,facing) in [(1,Direction::Down),(2,Direction::Up),(3,Direction::Left),(4,Direction::Right)] {
            let mut g=game_on("Route1",10,6);g.enter_map("Route1",10,6);g.actor.set_facing(facing);
            g.start_teleport_task();assert_eq!(g.teleport_task.as_ref().unwrap().phase.data,[0;16]);
            g.update(&InputState::new());
            let initial=g.teleport_task.as_ref().unwrap().initial_y;
            let mut count=0;
            for line in include_str!("../../../../../docs/regression-teleport-phase-rom/trace.csv").lines().skip(1) {
                let v:Vec<&str>=line.split(',').collect();
                if v[0]!="0" || v[1].parse::<u8>().unwrap()!=direction || v[2]!="1" {continue;}
                g.update(&InputState::new());
                let phase=&g.teleport_task.as_ref().unwrap().phase;
                let expected:Vec<u8>=v[12].as_bytes().chunks(2)
                    .map(|b|u8::from_str_radix(std::str::from_utf8(b).unwrap(),16).unwrap()).collect();
                let actual:Vec<u8>=phase.data.iter().flat_map(|x|x.to_le_bytes()).collect();
                assert_eq!(actual,expected,"{line}");
                assert_eq!(phase.direction,v[5].parse::<u8>().unwrap());
                assert_eq!(phase.y.wrapping_sub(initial),v[6].parse::<i16>().unwrap()-64);
                assert_eq!(phase.priority,v[8].parse::<u8>().unwrap());
                assert_eq!(phase.subsprite,v[9].parse::<u8>().unwrap());
                count+=1;
            }
            assert_eq!(count,90);
            assert_eq!(g.teleport_task.as_ref().unwrap().stage,TeleportStage::WaitForWarp);
        }
    }

    #[test]
    fn teleport_task_uses_stale_warp_music_and_selected_party_mon() {
        let mut g=game_on("Route1",10,6);g.enter_map("Route1",10,6);
        g.last_heal_warp=firered_data::heal_locations::LastHealWarp::from_legacy(Some(&("CeruleanCity".into(),0,0)));
        g.sfx.bgm(firered_data::sfx::id_of(GameMap::music("Route1")).unwrap());
        g.start_teleport_task();
        for _ in 0..180 {g.update(&InputState::new());if g.teleport_task.as_ref().unwrap().stage==TeleportStage::WaitForWarp {break;}}
        assert!(g.sfx.map_music_stopped(),"stale current Route1 destination keeps its same song");
        assert_eq!(g.warp_destination.map(),Some("Route1"));
        assert_eq!(g.last_heal_warp.map(),Some("CeruleanCity"));
        let mut g=game_on("Route1",10,6);g.party.push(g.party[0].clone());g.field_effect_args.insert(0,0);
        assert_eq!(g.field_move_from_party("TELEPORT",1),None);
        g.resolve_choice(Some(0));assert_eq!(g.show_mon.as_ref().unwrap().mon,1);
        assert_eq!(g.field_effect_args[&0],1);
    }

    #[test]
    fn teleport_task_continue_retains_zero_boot_warp_cache_and_waits_for_its_music() {
        let mut g=game_on("Route1",10,6);let save=g.to_save();
        assert_eq!(g.warp_destination.0,[0;8]);
        g.load_save(&save);assert_eq!(g.warp_destination.0,[0;8],"ordinary Continue does not set sWarpDestination");
        g.last_heal_warp=firered_data::heal_locations::LastHealWarp::from_legacy(Some(&("CeruleanCity".into(),0,0)));
        g.sfx.bgm(firered_data::sfx::id_of(GameMap::music("Route1")).unwrap());
        assert_ne!(GameMap::music("Route1"),GameMap::music(g.warp_destination.map().unwrap()));
        g.start_teleport_task();
        for _ in 0..180 {g.update(&InputState::new());if g.teleport_task.as_ref().unwrap().stage==TeleportStage::WaitForWarp {break;}}
        assert!(!g.sfx.map_music_stopped(),"boot cache requests the original map0 song fade");
        assert_eq!(g.warp_destination.0,[0;8],"heal warp is copied only after both gates");
        for _ in 0..31 {g.update(&InputState::new());assert_eq!(g.map.name(),"Route1");}
        for _ in 0..10 {g.update(&InputState::new());if g.map.name()=="CeruleanCity" {break;}}
        assert_eq!(g.map.name(),"CeruleanCity");assert_eq!(g.warp_destination,g.last_heal_warp);
        // A normal Continue in an existing session does not rewrite the volatile cache either.
        g.enter_map("Route1",10,6);let cache=g.warp_destination;
        g.load_save(&save);assert_eq!(g.warp_destination,cache);
    }

    #[test]
    fn teleport_task_completes_at_all_twenty_native_heal_points() {
        for row in firered_data::heal_locations::table().values() {
            let mut g=game_on("Route1",10,6);g.enter_map("Route1",10,6);
            g.last_heal_warp.set_location(row);let raw=g.last_heal_warp;
            g.start_teleport_task();let mut arrived=false;
            for _ in 0..500 {
                g.update(&InputState::new());
                if g.map.name()==row.map {arrived=true;}
                if g.teleport_task.is_none() {break;}
            }
            assert!(arrived && g.teleport_task.is_none(),"{}",row.map);
            assert_eq!(g.actor.tile(),(row.x,row.y),"{}",row.map);
            assert_eq!(g.player_sprite_y_offset,0);assert_eq!(g.player_jump_z,0);
            assert_eq!(g.warp_destination,raw,"full native destination copy");
            assert!(!g.script_lock && !g.camera_locked);
        }
    }

    #[test]
    fn teleport_destination_matches_all_original_cpu_last_heal_warps() {
        let mut g = game_on("Route1", 10, 6);
        let mut count = 0;
        for line in include_str!("../../../../../docs/regression-teleport-destination-rom/trace.csv").lines().skip(1) {
            let v: Vec<i32> = line.split(',').map(|x| x.parse().unwrap()).collect();
            let numeric = ((v[1] << 8) | v[2]) as u16;
            let row = firered_data::heal_locations::table().values().find(|row|
                firered_data::rom_maps::map_numeric_of(&row.map) == Some(numeric)).unwrap();
            assert_eq!((row.x, row.y), (v[4], v[5]), "native last-heal {line}");
            assert_eq!(v[3], -1);
            let center = row.center.as_ref().unwrap();
            assert_eq!(firered_data::rom_maps::map_numeric_of(center), Some(((v[6]<<8)|v[7]) as u16));
            assert_eq!(row.respawn, Some((v[9],v[10])), "native whiteout {line}");
            assert_eq!(v[8], -1);
            let (x,y) = row.respawn.unwrap();
            for legacy_map in [center, &row.map] {
                g.last_heal = Some((legacy_map.clone(),x,y));
                g.last_heal_warp = firered_data::heal_locations::LastHealWarp::from_legacy(g.last_heal.as_ref());
                let old = g.last_heal.clone();
                assert_eq!(g.field_move_from_party("TELEPORT",0), None);
                assert_eq!(g.dialogue.as_ref().unwrap().pages[0].lines.len(), 2,
                    "healing place must be on the native second line");
                assert!(matches!(&g.pending_choice, Some(ChoiceAction::FieldMoveTeleport(map,dx,dy))
                    if map==&row.map && (*dx,*dy)==(v[4],v[5])), "{line}");
                assert_eq!(g.last_heal,old,"whiteout identity must remain available");
            }
            count += 1;
        }
        assert_eq!(count,20);
    }

    #[test]
    fn native_last_heal_warp_survives_continue_and_overrides_legacy_center() {
        use firered_data::heal_locations::LastHealWarp;
        let mut g = game_on("Route1",10,6);
        g.last_heal=Some(("PalletTown_PlayersHouse_1F".into(),4,6));
        // Original map identity, noncanonical signed16 coordinates, padding.
        g.last_heal_warp=LastHealWarp([3,3,255,173,31,0,9,0]);
        let mut saved=g.to_save();
        let json=saved.to_json();
        saved=SaveState::from_json(&json).unwrap();
        let mut loaded=FireRedGame::new(&saved.map).unwrap();loaded.load_save(&saved);
        assert_eq!(loaded.last_heal_warp,g.last_heal_warp);
        assert_eq!(loaded.last_heal_teleport_destination(),Some(("CeruleanCity".into(),31,9)));
        assert_eq!(loaded.field_move_from_party("TELEPORT",0),None);
        assert!(matches!(loaded.pending_choice,Some(ChoiceAction::FieldMoveTeleport(ref m,31,9)) if m=="CeruleanCity"));
        // Whiteout looks up the centre by map identity, ignoring raw x/y.
        loaded.do_whiteout();
        assert_eq!(loaded.map.name(),"CeruleanCity_PokemonCenter_1F");
        assert_eq!(loaded.actor.tile(),(7,4));
        assert_eq!(loaded.last_heal_warp.coords(),(22,20),"arrival OnTransition writes canonical last heal");
        assert_eq!(loaded.last_heal_warp.0[3],173,"setrespawn does not clear alignment byte");
        // Continue retains all signed16 values, rather than narrowing to table/s8.
        saved.last_heal_warp=Some(LastHealWarp([3,3,255,91,0,128,255,127]));
        loaded.load_save(&saved);
        let map=loaded.registry.get("CeruleanCity");
        assert_eq!(loaded.last_heal_teleport_destination(),Some(("CeruleanCity".into(),map.map_width() as i32/2,map.map_height() as i32/2)));
        assert_eq!(loaded.last_heal_warp.coords(),(-32768,32767));
        assert_eq!(loaded.to_save().last_heal_warp,saved.last_heal_warp);
        // Positive warp ids use the destination map's warp tile like WarpIntoMap.
        saved.last_heal_warp=Some(LastHealWarp([7,3,0,91,0,128,255,127]));
        loaded.load_save(&saved);
        let events=MapEvents::parse(loaded.registry.get("CeruleanCity_PokemonCenter_1F").events_json()).unwrap();
        let (x,y)=events.warp_tile(0).unwrap();
        assert_eq!(loaded.last_heal_teleport_destination(),Some(("CeruleanCity_PokemonCenter_1F".into(),x,y)));
        saved.last_heal_warp=Some(LastHealWarp([3,3,127,91,23,0,20,0]));
        loaded.load_save(&saved);
        assert_eq!(loaded.last_heal_teleport_destination(),Some(("CeruleanCity".into(),23,20)),"out-of-range warp uses raw coordinates");
    }

    #[test]
    fn native_last_heal_warp_updates_on_entry_not_party_healing() {
        use firered_data::heal_locations::LastHealWarp;
        let mut g=game_on("Route1",10,6);
        g.last_heal_warp=LastHealWarp([3,3,255,171,31,0,9,0]);
        let label="Route22_NorthEntrance_EventScript_BoulderBadgeGuard";
        let mut run=ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,label:label.into(),owner:None,frames:vec![(label.into(),0)],
            last_trainer:None, text_pointer: None,wait:ScriptWait::None,delay:0};
        g.party[0].hp=1;
        g.stub_stmt=Some(firered_data::object_scripts::Stmt {cmd:"special",args:vec!["HealPlayerParty"]});
        g.step_script(&mut run);
        assert_eq!(g.party[0].hp,g.party[0].max_hp);
        assert_eq!(g.last_heal_warp.0,[3,3,255,171,31,0,9,0],"healing is not setrespawn");
        g.stub_stmt=Some(firered_data::object_scripts::Stmt {cmd:"setrespawn",args:vec!["HEAL_LOCATION_NONE"]});
        g.step_script(&mut run);
        assert_eq!(g.last_heal_warp.0,[3,3,255,171,31,0,9,0],"invalid heal id is a no-op");
        g.enter_map("CeladonCity_PokemonCenter_1F",4,8);
        assert_eq!(g.last_heal_warp.map(),Some("CeladonCity"));
        assert_eq!(g.last_heal_warp.coords(),(48,12));
        assert_eq!(g.last_heal_warp.0[3],171);
        let saved=g.to_save();
        g.enter_map("Route1",10,6);
        g.load_save(&saved);
        assert_eq!(g.last_heal_warp,saved.last_heal_warp.unwrap());
    }

    #[test]
    fn teleport_legacy_center_destination_survives_continue_and_missing_identity_refuses() {
        let mut g = game_on("Route1",10,6);
        g.last_heal = Some(("CeruleanCity_PokemonCenter_1F".into(),7,4));
        let mut saved = g.to_save(); saved.last_heal_warp=None;
        let mut loaded = FireRedGame::new(&saved.map).unwrap(); loaded.load_save(&saved);
        assert_eq!(loaded.last_heal_teleport_destination(),Some(("CeruleanCity".into(),22,20)));
        loaded.last_heal=None;
        loaded.last_heal_warp=firered_data::heal_locations::LastHealWarp::DUMMY;
        assert_eq!(loaded.field_move_from_party("TELEPORT",0).as_deref(),Some("Can't use that here."));
        loaded.last_heal=Some(("MtMoon_1F".into(),5,5));
        assert!(loaded.last_heal_teleport_destination().is_none());
    }

    #[test]
    fn script_map_music_stop_waits_for_task_instead_of_fixed_delay() {
        for active in [false, true] {
            let mut g = game_on("Route22", 5, 5);
            g.sfx = crate::sfx::SfxBus::new();
            if active { g.sfx.bgm(firered_data::sfx::MUS_EVOLUTION); }
            let label = "Route22_NorthEntrance_EventScript_BoulderBadgeGuard";
            let mut run = ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy, label: label.into(), owner: None,
                frames: vec![(label.into(), 0)], last_trainer: None, text_pointer: None,
                wait: ScriptWait::None, delay: 0 };
            g.stub_stmt = Some(firered_data::object_scripts::Stmt {
                cmd: "special", args: vec!["Script_FadeOutMapMusic"] });
            assert!(matches!(g.step_script(&mut run), ScriptFlow::Wait));
            assert_eq!(run.wait, ScriptWait::MapMusic);
            assert_eq!(run.delay, 0);
            run.frames.clear(); // Completion is observable without unrelated script commands.
            g.script_run = Some(run);
            let ready = if active {65} else {1};
            for frame in 1..=ready {
                g.sfx.frame_tick(); g.tick_script_run();
                assert_eq!(g.script_run.is_none(), frame == ready, "active={active} frame={frame}");
            }
        }
    }
    #[test]
    fn fadeoutbgm_blocks_the_script_for_the_whole_fade() {
        const JIGGLYPUFF: &str = "PewterCity_PokemonCenter_1F_EventScript_Jigglypuff";
        let mut g = game_on("PewterCity_PokemonCenter_1F", 6, 6);
        assert!(g.start_object_script(JIGGLYPUFF, None));
        settle_script_opening(&mut g);
        assert_eq!(
            g.script_run.as_ref().map(|r| r.delay).unwrap_or(0),
            64,
            "fadeoutbgm 0 waits out the 64-frame fade (4 * 1 speed, 16 steps)"
        );
        idle_frames(&mut g, 60);
        assert!(field082_registered_text(&g).is_none(),
            "the script is still inside the fade at frame 60"
        );
        idle_frames(&mut g, 8);
        let text = field082_registered_text(&g).unwrap_or_default();
        assert!(text.contains("JIGGLYPUFF"), "the song's own box is up: {text}");
        let played: Vec<&str> = g
            .sfx
            .recent()
            .iter()
            .filter(|e| e.source == crate::sfx::SfxSource::PlayBgm)
            .map(|e| e.name.as_ref())
            .collect();
        assert!(
            played.contains(&"MUS_JIGGLYPUFF"),
            "the fade-out is followed by the song: {played:?}"
        );
    }

    /// M585：执行器的帧语义照原作——`ScriptContext_RunScript`（src/script.c:82）
    /// 一帧内**连续执行** `RunScriptCommand`，直到某条指令报告"要等"才停；
    /// 端口以前每帧最多 4 条（`SCRIPT_CMDS_PER_FRAME`），会把纯瞬间命令的链条
    /// 摊成好几帧。这里拿硬币柜台的一条真脚本量：答完列表后 copyvar×2 +
    /// 四条 `goto_if_eq` + 整个 `Buy50Coins` 体 + `BoughtCoins` 的三条瞬间命令
    /// （共 18 条）在任务启用脚本后的下一回调连续跑完，收据框立即立起来。
    #[test]
    fn a_script_runs_until_it_waits_not_a_few_commands_a_frame() {
        const CLERK: &str = "CeladonCity_GameCorner_EventScript_CoinsClerk";
        let mut g = game_on("CeladonCity_GameCorner", 6, 3);
        g.bag.add("COIN_CASE", 1);
        // The script's own gate is the flag the Celadon Restaurant sets.
        g.set_flag("FLAG_GOT_COIN_CASE");
        g.money = 10000;
        assert!(g.start_object_script(CLERK, None));
        settle_script_opening(&mut g);
        // The whole head — `showmoneybox`/`showcoinsbox`/`message` — runs in
        // the start frame and stops on the box.
        assert!(field082_registered_text(&g).is_some(), "the greeting box is up in the start frame");
        // A bare message waits for its printer, then creates the list. Page
        // only its \p prompt; a fresh A on the menu's creation callback is
        // already menu input in the original priority-80 task.
        field029_multichoice(&mut g, "coin clerk printer completion creates list");
        assert!(g.multichoice.is_some(), "the clerk's own list owns the field");
        // Task80 answers row0, after this callback's script phase. The next
        // callback runs all eighteen bytecode commands without an extra cap.
        press(&mut g, GbButton::A);
        assert!(g.multichoice.is_none(), "the task removed its own window");
        assert_eq!((g.coins, g.money), (200, 10000), "bytecode has not resumed in RunTasks");
        idle_frames(&mut g, 1);
        assert_eq!(g.coins, 200 + 50, "the next script callback executes the complete chain");
        assert_eq!(g.money, 10000 - 1000, "and the money did too");
        assert!(
            field082_registered_text(&g).is_some_and(|text|text.contains("Here are your COINS")),
            "the receipt box is up in that first resumed script callback: {:?}",
            g.dialogue.as_ref().map(|d| d.text().to_string())
        );
        assert!(g.multichoice.is_none(), "the list is gone");
    }

    /// M585：声音等待等的是**声音本身的长度**，不是固定帧数——`waitse` 是
    /// `IsSEPlaying`（src/scrcmd.c:889-901），`waitfanfare` 是
    /// `IsFanfareTaskInactive`（:909-918），`waitmoncry` 是 `IsCryFinished`
    /// （:2097-2101）。SE 的长度来自资产的渲染秒数（60fps），叫声来自
    /// `assets/cries/index.json` 的秒数。
    #[test]
    fn sound_waits_last_the_sounds_own_length() {
        // SE_LEDGE's own length: the M4A sequence's frame count is what the
        // player stays busy for — the clock `IsSEPlaying` reads — and the
        // rendered WAV agrees with it to within its release tail (0.217 s =
        // 13 frames against the sequence's 11).
        let se = firered_data::sfx::se_for(firered_data::sfx::SE_LEDGE)
            .expect("SE_LEDGE is rendered");
        let se_frames = firered_data::sfx::lookup(firered_data::sfx::SE_LEDGE)
            .expect("SE_LEDGE is in the song table")
            .frames;
        assert_eq!(se_frames, 11, "the sequence's own length");
        assert!(
            (se.seconds * 60.0 - se_frames as f32).abs() < 3.0,
            "the render is the same cue: {} s vs {} frames",
            se.seconds,
            se_frames
        );
        let mut g = game_on("Route1", 10, 6);
        // A one-statement run that plays the cue then waits for it, the way
        // every script does: the stub mechanic is the port's test-only door
        // into "the script reaches this statement now".
        g.sfx.play(firered_data::sfx::SE_LEDGE);
        let started = g.sfx.frame();
        assert_eq!(
            g.sfx.se_busy_until(),
            Some(started + se_frames),
            "the bus holds the SE for its own length"
        );
        let mut run = ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: "Route22_NorthEntrance_EventScript_BoulderBadgeGuard".to_string(),
            owner: None,
            frames: vec![(
                "Route22_NorthEntrance_EventScript_BoulderBadgeGuard".to_string(),
                0,
            )],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        };
        g.stub_stmt = Some(firered_data::object_scripts::Stmt {
            cmd: "waitse",
            args: vec![],
        });
        assert!(
            matches!(g.step_script(&mut run), ScriptFlow::Wait),
            "the stub is the statement that ran"
        );
        assert_eq!(
            run.delay, se_frames,
            "`waitse` holds the run for the SE's own length"
        );
        // And the cry's own clock: PIDGEY's rendered cry is X frames long.
        let cry = firered_data::cries::cry("PIDGEY").expect("PIDGEY has a cry");
        let cry_frames = (cry.seconds() * 60.0).round() as u32;
        g.sfx.cry("PIDGEY", firered_data::cries::CryMode::Normal, 0);
        let started = g.sfx.frame();
        assert_eq!(
            g.sfx.cry_busy_until(),
            Some(started + cry_frames),
            "`waitmoncry` waits the cry out"
        );
        let mut run = ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: "Route22_NorthEntrance_EventScript_BoulderBadgeGuard".to_string(),
            owner: None,
            frames: vec![(
                "Route22_NorthEntrance_EventScript_BoulderBadgeGuard".to_string(),
                0,
            )],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        };
        g.stub_stmt = Some(firered_data::object_scripts::Stmt {
            cmd: "waitmoncry",
            args: vec![],
        });
        assert!(
            matches!(g.step_script(&mut run), ScriptFlow::Wait),
            "held for the cry"
        );
        assert_eq!(run.delay, 0);
        assert_eq!(run.wait, ScriptWait::Cry);
        assert!(!g.sfx.script_cry_finished());
    }

    #[test]
    fn script_cry_all_static_encounter_assets_use_encounter_parameters() {
        let fixtures=[
            ("BirthIsland_Exterior_EventScript_Triangle","BirthIsland_Exterior_EventScript_Deoxys","DEOXYS"),
            ("CeruleanCave_B1F_EventScript_Mewtwo","CeruleanCave_B1F_EventScript_Mewtwo","MEWTWO"),
            ("MtEmber_Summit_EventScript_Moltres","MtEmber_Summit_EventScript_Moltres","MOLTRES"),
            ("NavelRock_Base_EventScript_Lugia","NavelRock_Base_EventScript_Lugia","LUGIA"),
            ("PowerPlant_EventScript_Electrode1","PowerPlant_EventScript_Electrode1","ELECTRODE"),
            ("PowerPlant_EventScript_Electrode2","PowerPlant_EventScript_Electrode2","ELECTRODE"),
            ("PowerPlant_EventScript_Zapdos","PowerPlant_EventScript_Zapdos","ZAPDOS"),
            ("Route12_EventScript_Snorlax","Route12_EventScript_Snorlax","SNORLAX"),
            ("Route16_EventScript_Snorlax","Route16_EventScript_Snorlax","SNORLAX"),
            ("SeafoamIslands_B4F_EventScript_Articuno","SeafoamIslands_B4F_EventScript_Articuno","ARTICUNO"),
            ("ThreeIsland_BerryForest_EventScript_Lostelle","ThreeIsland_BerryForest_EventScript_Lostelle","HYPNO"),
            ("FourIsland_IcefallCave_Back_EventScript_LoreleiRocketsScene","FourIsland_IcefallCave_Back_EventScript_LoreleiRocketsScene","LAPRAS"),
            ("NavelRock_Summit_EventScript_HoOh","NavelRock_Summit_EventScript_HoOh","HO_OH"),
        ];
        let mut g=game_on("Route1",10,6);g.sfx.enable_external_audio();
        for (root,block,species) in fixtures {
            let script=firered_data::object_scripts::get(root)
                .or_else(||firered_data::object_scripts::get_trigger(root)).unwrap();
            let pc=script.stmts[block].iter().position(|s|s.cmd=="playmoncry").unwrap();
            let mut run=ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,label:root.into(),owner:None,frames:vec![(block.into(),pc)],last_trainer:None, text_pointer: None,wait:ScriptWait::None,delay:0};
            assert!(matches!(g.step_script(&mut run),ScriptFlow::Continue));
            let event=g.sfx.recent().back().unwrap();
            assert_eq!(event.name,species,"{root}");assert_eq!(event.cry_mode,Some("encounter"));
            assert_eq!(event.volume,90);assert_eq!(event.pan,0);
            assert!(matches!(g.sfx.take_audio_commands().as_slice(),[crate::sfx::AudioCommand::Request(req)]
                if req.source==crate::sfx::SfxSource::ScriptCry && req.cry_mode==Some(firered_data::cries::CryMode::Encounter)));
        }
    }

    #[test]
    fn script_cry_modes_resolve_constants_numbers_and_vars_and_wait_is_live() {
        use firered_data::cries::CryMode;
        let mut g=game_on("Route1",10,6);
        let label="Route22_NorthEntrance_EventScript_BoulderBadgeGuard";
        let fresh=|| ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,label:label.into(),owner:None,frames:vec![(label.into(),0)],last_trainer:None, text_pointer: None,wait:ScriptWait::None,delay:0};
        g.set_var("VAR_0x8005",2);
        for token in ["CRY_MODE_ENCOUNTER","2","VAR_0x8005"] {
            let mut run=fresh();
            g.stub_stmt=Some(firered_data::object_scripts::Stmt {cmd:"playmoncry",args:vec!["SPECIES_DEOXYS",token]});
            assert!(matches!(g.step_script(&mut run),ScriptFlow::Continue));
            let event=g.sfx.recent().back().unwrap();
            assert_eq!(event.name,"DEOXYS");assert_eq!(event.cry_mode,Some("encounter"));assert_eq!(event.volume,90);
        }
        assert_eq!(g.token_value("CRY_MODE_WEAK_DOUBLES"),12);
        let mut run=fresh();
        g.stub_stmt=Some(firered_data::object_scripts::Stmt {cmd:"waitmoncry",args:vec![]});
        assert!(matches!(g.step_script(&mut run),ScriptFlow::Wait));
        assert_eq!(run.wait,ScriptWait::Cry);assert_eq!(run.delay,0);
        g.script_run=Some(run);
        g.sfx.script_cry("BULBASAUR",CryMode::Roar1);
        for _ in 0..10 {g.sfx.frame_tick();g.tick_script_run_budget(0);assert!(g.script_run.is_some());}
        // Replaying a cry after the wait began must move the live endpoint.
        g.sfx.script_cry("CHARIZARD",CryMode::Faint);
        // Retail probe: CHARIZARD Faint unlinks/removes its task at 67;
        // the field script observes removal on the following poll at 68.
        for _ in 0..67 {
            g.sfx.frame_tick();g.tick_script_run_budget(0);
            assert_eq!(g.script_run.as_ref().unwrap().wait,ScriptWait::Cry);
        }
        g.sfx.frame_tick();g.tick_script_run_budget(0);
        assert_eq!(g.script_run.as_ref().unwrap().wait,ScriptWait::None);
    }

    /// M574：`waitbuttonpress` 的等待语义——按键之前脚本不动，按下之后继续
    /// （`ScrCmd_waitbuttonpress` 等的是**一次按下**，按住不算）。
    #[test]
    fn waitbuttonpress_holds_the_script_until_a_press() {
        const GUARD: &str = "Route22_NorthEntrance_EventScript_BoulderBadgeGuard";
        let mut g = game_on("Route22_NorthEntrance", 4, 9);
        g.set_flag("FLAG_BADGE01_GET");
        assert!(g.start_object_script(GUARD, None));
        settle_script_opening(&mut g);
        // The script pages through its messages (`message` + `waitmessage`),
        // plays its fanfare (`playfanfare MUS_LEVEL_UP` + `waitfanfare`, whose
        // wait is the fanfare's *own* length since M585, src/scrcmd.c:909-918)
        // and then parks on `waitbuttonpress`. Pressing A drives it there; from
        // then on it is the button edge that decides.
        let mut frames = 0;
        while frames < 900
            && g.script_run.as_ref().map(|r| r.wait != ScriptWait::Button).unwrap_or(false)
        {
            press(&mut g, GbButton::A);
            frames += 1;
        }
        let run = g.script_run.as_ref().expect("the run is held");
        assert_eq!(
            run.wait,
            ScriptWait::Button,
            "the script is parked on the button wait"
        );
        // Idling alone never moves it …
        idle_frames(&mut g, 60);
        assert_eq!(
            g.script_run.as_ref().map(|r| r.wait.clone()),
            Some(ScriptWait::Button),
            "no press, no progress"
        );
        assert_ne!(g.vars.get("VAR_MAP_SCENE_ROUTE23"), 1, "the script has not moved on");
        // … a press does.
        press(&mut g, GbButton::A);
        idle_frames(&mut g, 4);
        assert_eq!(g.vars.get("VAR_MAP_SCENE_ROUTE23"), 1, "the guard walked on");
    }

    /// M574：`pokemart` 开出脚本给的物品表（同一个商店界面），买一件扣钱入包，
    /// 关掉商店后脚本自己往下走。
    #[test]
    fn a_script_pokemart_opens_its_own_list() {
        const CLERK: &str = "CeladonCity_DepartmentStore_2F_EventScript_ClerkItems";
        let mut g = game_on("CeladonCity_DepartmentStore_2F", 5, 5);
        g.money = 5000;
        let clerk = g.npcs.iter().position(|n| n.active && n.script == CLERK).unwrap();
        assert!(g.start_object_script(CLERK, Some(clerk)));
        settle_script_opening(&mut g);
        // The greeting comes first (`message Text_MayIHelpYou` + `waitmessage`)
        // and **stays on screen** while the `pokemart` opens its menu (M743) —
        // there is no press between the two, so the box is still up while the
        // shop's own input owns the frames (its dispatch runs first). The press
        // below only speeds the printer up (`canABSpeedUpPrint`).
        field029_drive_until(&mut g,"clerk greeting printer -> actual shop owner",|g|g.shop.is_some());
        assert!(field082_registered_text(&g).is_some(), "the greeting source remains registered");
        // Capture actual Game output only when the focused runtime validation
        // requests it; these images do not assert original shop-VM equivalence.
        let capture=|game:&mut FireRedGame,phase:&str| {
            if let Ok(folder)=std::env::var("FRLG_SCRIPT_SHOP_CAPTURE_DIR") {
                let folder=std::path::PathBuf::from(folder);
                std::fs::create_dir_all(&folder).unwrap();
                let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
                game.draw(&mut fb);let path=folder.join(format!("{phase}.png"));
                fb.save_png(&path).unwrap();println!("actual shop capture: {}",path.display());
            }
        };
        capture(&mut g,"entry");
        press(&mut g, GbButton::A); // BUY entry row
        shop_buy_wait_ready(&mut g);
        capture(&mut g,"list");
        let shop = g.shop.as_ref().expect("the mart opened");
        let stock = shop.debug_stock().to_vec();
        assert!(
            stock.contains(&"GREAT_BALL".to_string()) && stock.contains(&"SUPER_POTION".to_string()),
            "the script's own list: {stock:?}"
        );
        assert_eq!(
            g.script_run.as_ref().map(|r| r.wait.clone()),
            Some(ScriptWait::Shop),
            "the script waits for the shop"
        );
        // Buy the first row: A opens the how-many dialogue, A takes the
        // amount, A on the "…Okay?" row pays.
        let money_before = g.money;
        let item = stock[0].clone();
        let before = g.bag.count(&item);
        press(&mut g, GbButton::A);
        shop_buy_wait_text(&mut g);
        assert!(g.shop.as_ref().unwrap().prompt.is_some(),"real quantity prompt");
        capture(&mut g,"quantity");
        press(&mut g, GbButton::A);
        shop_buy_wait_text(&mut g);
        assert!(g.shop.as_ref().unwrap().prompt.as_ref().unwrap().confirm,"real confirmation");
        capture(&mut g,"confirmation");
        press(&mut g, GbButton::A);
        shop_buy_wait_text(&mut g);
        assert!(g.shop.as_ref().unwrap().await_ack,"actual receipt owns input");
        capture(&mut g,"receipt");
        assert!(g.money < money_before, "the clerk charged for {item}");
        assert_eq!(g.bag.count(&item), before + 1, "{item} landed in the bag");
        // B / A out of the receipt and the menu: the script walks on.
        press(&mut g, GbButton::B);
        press(&mut g, GbButton::B);
        field029_drive_until(&mut g, "buy return printer", |g|
            g.shop.as_ref().is_some_and(|s| s.phase == shop_menu::ShopPhase::Entry));
        capture(&mut g,"returned-entry");
        press(&mut g, GbButton::B);
        assert!(g.shop.is_none(), "the shop entry closed");
        idle_frames(&mut g, 8);
        assert!(
            field082_registered_text(&g).is_some_and(|text|text.contains("Please come again")),
            "the clerk's own goodbye: {:?}",
            field082_registered_text(&g)
        );
    }

    /// M574：`incrementgamestat` / `getgamestat` 走 `game_stat.h` 的通用计数表，
    /// 进存档；端口自己的 `ledges_hopped` 也并进同一套（旧存档字段照读）。
    #[test]
    fn game_stats_count_and_ride_the_save() {
        let mut g = game_on("Route1", 10, 6);
        assert_eq!(g.game_stats.get("GAME_STAT_USED_CUT"), 0);
        for _ in 0..3 {
            g.game_stats.increment("GAME_STAT_USED_CUT");
        }
        assert_eq!(g.game_stats.get("GAME_STAT_USED_CUT"), 3);
        // The port's own ledge tally lands in the same table (id 43)…
        g.ledges_hopped = 2;
        g.game_stats.set("GAME_STAT_JUMPED_DOWN_LEDGES", g.ledges_hopped);
        // …and the save carries both.
        let save = g.to_save();
        let mut g2 = FireRedGame::new("Route1").unwrap();
        g2.load_save(&save);
        assert_eq!(g2.game_stats.get("GAME_STAT_USED_CUT"), 3, "the counter rides the save");
        assert_eq!(g2.game_stats.get("GAME_STAT_JUMPED_DOWN_LEDGES"), 2);
        // A script's `incrementgamestat` reaches the same store.
        assert!(g2.start_object_script(
            "CeladonCity_Condominiums_3F_EventScript_GraphicArtist",
            None
        ));
        settle_script_opening(&mut g2);
        assert_eq!(g2.game_stats.get("GAME_STAT_SAVED_GAME"), 0, "nothing else moved");
    }

    /// M574：秘传技字段效果的三个命令——`checkpartymove` 写真结果（槽位或
    /// `PARTY_SIZE`，外加该成员的物种）、`setfieldeffectargument` 进槽位、
    /// `dofieldeffect` 只认端口真做得了的三种（其余整体停下，不假装做过）。
    /// 用原作的砍树脚本本身驱动（`EventScript_CutTree`，data/scripts/field_moves.inc）。
    #[test]
    fn the_field_effect_commands_report_what_the_port_can_do() {
        const CUT: &str = "EventScript_CutTree";
        let script = firered_data::object_scripts::get(CUT).expect("the cut script");
        let stmts = script.stmts.get(CUT).expect("its own frame");
        let at = |cmd: &str| {
            stmts.iter().position(|s| s.cmd == cmd).unwrap_or_else(|| panic!("{cmd}"))
        };
        let (check, setarg, dfl) = (at("checkpartymove"), at("setfieldeffectargument"), at("dofieldeffect"));

        let mut g = game_on("Route1", 10, 6);
        g.party.clear();
        g.party.push(firered_data::Mon::new(&g.pokedex, "CHARMANDER", 5, &["SCRATCH"]));
        g.party.push(firered_data::Mon::new(&g.pokedex, "SQUIRTLE", 5, &["CUT"]));
        g.set_flag("FLAG_BADGE02_GET");
        let run = |pc: usize| ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: CUT.into(),
            owner: None,
            frames: vec![(CUT.into(), pc)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        };
        let mut r = run(check);
        g.step_script(&mut r);
        assert_eq!(g.vars.get("VAR_RESULT"), 1, "SQUIRTLE is slot 1");
        assert_eq!(
            g.vars.get("VAR_0x8004"),
            g.pokedex.national_no("SQUIRTLE").unwrap(),
            "and its species rides VAR_0x8004"
        );
        // `setfieldeffectargument 0, VAR_RESULT` stores the slot.
        let mut r = run(setarg);
        g.step_script(&mut r);
        assert_eq!(g.field_effect_args.get(&0), Some(&1));
        // The port plays the three obstacle effects …
        let mut r = run(dfl);
        assert!(
            matches!(g.step_script(&mut r), ScriptFlow::Continue),
            "the cut effect runs"
        );
        // … and stops for the ones it cannot honestly play.
        assert!(g.run_field_effect("FLDEFF_USE_SURF"));
        assert_eq!(g.surf_effect.as_ref().map(|e|(e.hold,e.fade)),Some((0,16)));
        assert!(!g.run_field_effect("FLDEFF_USE_FLASH"));
        // Nobody knowing the move reports PARTY_SIZE, like the reference.
        g.party[1] = firered_data::Mon::new(&g.pokedex, "SQUIRTLE", 5, &["TACKLE"]);
        let mut r = run(check);
        g.step_script(&mut r);
        assert_eq!(g.vars.get("VAR_RESULT"), 6, "PARTY_SIZE");
    }
    /// M575：`multichoice` 窗口照 `DrawVerticalMultichoiceMenu`
    /// （src/script_menu.c:713-751）：宽度 = (最宽一行像素 + 9) / 8 + 1 格、高度取
    /// `GetMCWindowHeight` 的表、超出 28 格宽会被往左拉。窗口本体就是端口既有的
    /// `MultichoiceMenu`（标准窗框、行距 14px、光标在窗口自身 x 0），脚本路径不另造画法。
    #[test]
    fn the_multichoice_window_uses_the_references_geometry() {
        // Two rows ("YES"/"NO"): the widest is 3 glyphs ≈ 19px -> (19+9)/8+1 = 4
        // tiles wide; two rows -> the height table's 4.
        let rows = ["YES".to_string(), "NO".to_string()];
        let menu = ScriptMultichoice::new(&rows, 19, 8, false);
        assert_eq!(menu.window(), (20 * 8, 9 * 8, 4 * 8, 4 * 8));
        // Pulled left when it would run off the 28-tile screen.
        let rows = ["A VERY LONG ROW".to_string(), "SHORT".to_string()];
        let menu = ScriptMultichoice::new(&rows, 24, 0, false);
        let (x, _, w, _) = menu.window();
        assert!(x + w <= 29 * 8, "content includes CreateWindowFromRect's extra tile: {x}+{w}");
        assert_eq!(x, (29 - w / 8) * 8);
        // The height table (`GetMCWindowHeight`).
        for (rows, tiles) in [(1usize, 2i32), (2, 4), (3, 6), (4, 7), (5, 9), (8, 14)] {
            let items: Vec<String> = (0..rows).map(|i| format!("R{i}")).collect();
            let menu = ScriptMultichoice::new(&items, 0, 0, false);
            assert_eq!(menu.window().3, tiles * 8, "{rows} rows");
        }
        // The rows keep the decomp's own escapes: "ABRA{CLEAR_TO 0x55}
        // {FONT_SMALL} 180 COINS" is a normal-font label, a `{CLEAR_TO}` column
        // and a small-font tail (`MultichoiceRow::from_text`).
        let prize = MultichoiceRow::from_text("ABRA{CLEAR_TO 0x55}{FONT_SMALL} 180 COINS");
        assert_eq!((prize.label.as_str(), prize.clear_to, prize.tail.as_str()), ("ABRA", 0x55, " 180 COINS"));
        assert!(!prize.small_label);
        let coins = MultichoiceRow::from_text("{FONT_SMALL} 50 COINS{CLEAR_TO 0x45}¥1,000");
        assert_eq!(
            (coins.label.as_str(), coins.small_label, coins.clear_to, coins.tail.as_str()),
            (" 50 COINS", true, 0x45, "¥1,000")
        );
    }

    /// M575：脚本开菜单、光标上下走、A 确认写 `VAR_RESULT`（行下标），脚本从下一条
    /// 继续（`ScriptContext_Enable` 那一半）。
    #[test]
    fn a_multichoice_answer_lands_in_var_result() {
        const NURSE: &str = "ViridianCity_PokemonCenter_1F_EventScript_Nurse";
        let mut g = game_on("ViridianCity_PokemonCenter_1F", 10, 4);
        // The nurse's own script drives the command end to end through the
        // frame loop below; its `multichoice` statement is the frame this run
        // stands on (the greeting has already been paged by the caller).
        let script = firered_data::object_scripts::get(NURSE).expect("the nurse's script");
        let (label, stmts) = script
            .stmts
            .iter()
            .find(|(_, st)| st.iter().any(|s| s.cmd == "multichoice"))
            .map(|(l, st)| (l.to_string(), st.clone()))
            .expect("a multichoice statement");
        let at = stmts.iter().position(|s| s.cmd == "multichoice").unwrap();
        // `run.label` is the *object*'s label (the table key), the frame is the
        // one carrying the statement.
        let mut run = ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: "ViridianCity_PokemonCenter_1F_EventScript_Nurse".to_string(),
            owner: None,
            frames: vec![(label, at)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        };
        g.vars.set("VAR_RESULT", 0);
        // Installing the run lets the frame loop drive it (the menu's input
        // comes from the script tick, like the reference's task).
        g.script_run = Some(run);
        idle_frames(&mut g, 2);
        let menu = g.multichoice.as_ref().expect("the window is up");
        assert_eq!(menu.rows(), ["YES", "NO"]);
        assert_eq!(menu.cursor(), 0);
        // Down moves to the second row (two rows do not wrap: `count > 3`).
        press(&mut g, GbButton::Down);
        assert_eq!(g.multichoice.as_ref().unwrap().cursor(), 1);
        // A confirms: VAR_RESULT is the row, the menu closes, the script runs
        // on to its next statement (the `switch` on VAR_RESULT).
        press(&mut g, GbButton::A);
        idle_frames(&mut g, 4);
        assert!(g.multichoice.is_none(), "the menu closed");
        assert_eq!(g.vars.get("VAR_RESULT"), 1, "the row index is the answer");
        // The script context came back (`ScriptContext_Enable`) and ran on:
        // `copyvar VAR_0x8000, VAR_RESULT` -> the `goto_if_eq` for row 1 ->
        // `EventScript_PkmnCenterNurse_Goodbye`'s own line.
        assert!(field082_registered_text(&g).is_some(),
            "the script ran on past the menu to its next statement"
        );
    }

    /// M575：B 取消写 `SCR_MENU_CANCEL`（127）；`ignoreBPress` 为真时**吞掉**这次
    /// 按下、菜单继续等（`Task_MultichoiceMenu_HandleInput`）。
    #[test]
    fn multichoice_cancel_and_ignore_b() {
        let rows = ["A".to_string(), "B".to_string()];
        let mut menu = ScriptMultichoice::new(&rows, 0, 0, false);
        assert_eq!(
            menu.update(&[GbButton::B]),
            Some(firered_data::multichoice::SCR_MENU_CANCEL),
            "a plain B cancels"
        );
        let mut menu = ScriptMultichoice::new(&rows, 0, 0, true);
        assert_eq!(menu.update(&[GbButton::B]), None, "ignoreBPress swallows it");
        assert_eq!(menu.update(&[GbButton::A]), Some(0), "and A still answers");
        // The nurses' macro argument is `FALSE | (TRUE << 1)`: the low bit is
        // FALSE there, so B cancels.
        assert!(!FireRedGame::ignore_b_press("FALSE | (TRUE << 1)"));
        assert!(FireRedGame::ignore_b_press("TRUE"));
        assert!(!FireRedGame::ignore_b_press("FALSE"));
    }

    /// M576：`ChoosePartyMon` —— 脚本停下（`special` + `waitstate`）等队伍页，
    /// 选中的槽位进 `VAR_0x8004`，B 退出写 `SLOT_CANCEL`（7）。
    /// 用 Route 2 的 REYLEY（阿伯蛇换 MR. MIME）的真实脚本走。
    #[test]
    fn choose_party_mon_hands_the_slot_to_the_script() {
        let run = |g: &mut FireRedGame, label: &str| {
            g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
                label: label.to_string(),
                owner: None,
                frames: vec![(label.to_string(), 0)],
                last_trainer: None, text_pointer: None,
                wait: ScriptWait::None,
                delay: 0,
            });
        };
        const REYLEY: &str = "Route2_House_EventScript_Reyley";
        let mut g = game_on("Route2_House", 5, 6);
        run(&mut g, REYLEY);
        // "Do you have an ABRA? …" YES, then the party page.
        until_choice(&mut g);
        press(&mut g, GbButton::A);
        for _ in 0..40 {
            if g.menu.is_some() {
                break;
            }
            idle_frames(&mut g, 2);
        }
        assert!(g.menu.is_some(), "the script's party page is up");
        pump_menu_entry(&mut g); // the page's own load + fade-in (M650)
        assert_eq!(g.script_overlay_kind(), Some("party"));
        assert_eq!(g.vars.get("VAR_0x8004"), 0, "the pick has not landed yet");
        // Pick the lead.
        press(&mut g, GbButton::A);
        assert_eq!(g.vars.get("VAR_0x8004"), 0, "slot 0 is the pick");
        for _ in 0..1000 {
            if g.native_party_choose.is_none() { break; }
            g.update(&InputState::new());
        }
        assert!(g.script_overlay_kind().is_none(), "the page closed");
        // Backing out instead (B) writes SLOT_CANCEL before the exit fade.
        let mut g = game_on("Route2_House", 5, 6);
        run(&mut g, REYLEY);
        until_choice(&mut g);
        press(&mut g, GbButton::A);
        for _ in 0..40 {
            if g.menu.is_some() {
                break;
            }
            idle_frames(&mut g, 2);
        }
        assert!(g.menu.is_some());
        pump_menu_entry(&mut g); // the page's own load + fade-in (M650)
        press(&mut g, GbButton::B);
        idle_frames(&mut g, 4);
        assert_eq!(g.vars.get("VAR_0x8004"), 7, "SLOT_CANCEL on cancel");
    }

    /// M576：`ChooseMonForMoveTutor` —— 真正的教招流程（Route 4 的 MEGA PUNCH
    /// 教学点）：队伍页选中一只，`VAR_RESULT` 回 TRUE，招到手。
    #[test]
    fn the_move_tutor_teaches_the_tutor_move() {
        let mut g = game_on("Route4", 5, 6);
        // Retain the original script fixture; every transition from the first
        // update onward uses physical input through the native Tutor owner.
        g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: "Route4_EventScript_MegaPunchTutor".to_string(),
            owner: None,
            frames: vec![("Route4_EventScript_MegaPunchTutor".to_string(), 0)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        });
        super::cape_brink_field_flow_tests::ordinary_mega_punch_course(&mut g);
        assert!(g.party[0].moves.iter().any(|(n, _)| n == "MEGA_PUNCH"));
        assert_eq!(g.vars.get("VAR_RESULT"), 1, "the lesson answers TRUE");
        assert!(g.menu.is_none(), "the page closed through its field callback");
    }

    /// M576：交换族端到端 —— Cinnabar 实验室的 GARETT（`INGAME_TRADE_SEEL`，
    /// PONYTA 换 SEELOR）。四个 special 全走：物种信息、队伍选择、物种核对、
    /// 建怪 + 交易场景，最后队伍里真的换成 SEELOR（表里的昵称/OT/个体值/等级
    /// 跟着走的那只）。
    #[test]
    fn an_in_game_trade_swaps_the_mons_the_table_asks_for() {
        let mut g = game_on("CinnabarIsland_PokemonLab_ExperimentRoom", 5, 6);
        let dex = firered_data::Pokedex::load();
        g.party.push(firered_data::Mon::new(&dex, "PONYTA", 22, &["EMBER", "TAIL_WHIP"]));
        g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: "CinnabarIsland_PokemonLab_ExperimentRoom_EventScript_Garett".to_string(),
            owner: None,
            frames: vec![(
                "CinnabarIsland_PokemonLab_ExperimentRoom_EventScript_Garett".to_string(),
                0,
            )],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        });
        // The ask box ("Do you have a PONYTA…?") is a YES/NO.
        until_choice(&mut g);
        press(&mut g, GbButton::A); // YES
        // The party page: pick the PONYTA (slot 1).
        for _ in 0..40 {
            if g.menu.is_some() {
                break;
            }
            idle_frames(&mut g, 2);
        }
        assert!(g.menu.is_some(), "the party page is up");
        pump_menu_entry(&mut g); // the page's own load + fade-in (M650)
        press(&mut g, GbButton::Down);
        press(&mut g, GbButton::A);
        idle_frames(&mut g, 4);
        // `EventScript_ChooseMonForInGameTrade` copies the slot into
        // `VAR_0x800A`; `VAR_0x8004` is later reused for the trade id.
        assert_eq!(g.vars.get("VAR_0x800A"), 1, "the PONYTA's slot");
        assert_eq!(
            g.vars.get("VAR_0x8009"),
            dex.native_species_id("PONYTA").unwrap(),
            "the table asked for native SPECIES_PONYTA"
        );
        // The trade scene owns the field until it ends (260 frames).
        let mut saw_scene = false;
        for _ in 0..600 {
            if g.script_overlay_kind() == Some("trade") {
                saw_scene = true;
            }
            if saw_scene && g.script_overlay_kind().is_none() {
                break;
            }
            idle_frames(&mut g, 1);
        }
        assert!(saw_scene, "the trade scene ran");
        assert_eq!(g.party.len(), 2);
        let traded = g.party.last().unwrap();
        assert_eq!(traded.species, "SEEL");
        assert_eq!(traded.nickname, "SEELOR");
        assert_eq!(traded.ot_name, "GARETT");
        assert_eq!(traded.level, 22, "the level follows the mon offered");
        assert_eq!(traded.ivs, [24, 15, 22, 16, 23, 22], "the table's IVs");
        assert!(traded.traded, "another trainer's mon");
        assert!(
            !g.party.iter().any(|m| m.species == "PONYTA"),
            "the PONYTA is gone: {:?}",
            g.party.iter().map(|m| m.species.clone()).collect::<Vec<_>>()
        );
    }
