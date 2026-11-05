use super::*;
use dotzuki_renderer::input::GbButton;

#[test]
fn fame_controller_continuous_inputs_match_original_task_kernel_and_list_menu() {
    let cases: serde_json::Value = serde_json::from_str(include_str!(
        "../../../assets/fame_checker_native/original/controller-cases.json"
    ))
    .unwrap();
    let mut callbacks = 0;
    for case in cases.as_array().unwrap() {
        let config = case["config"].as_u64().unwrap();
        let mut bank = Bank([0; 16]);
        for i in 0..16 {
            let pick = match config {
                0 => {
                    if i == 0 {
                        2
                    } else {
                        0
                    }
                }
                1 => {
                    if i < 7 {
                        i % 2 + 1
                    } else {
                        0
                    }
                }
                _ => 2,
            };
            let flags = match config {
                0 => 0,
                1 => match i % 3 {
                    0 => 0,
                    1 => 2,
                    _ => 63,
                },
                _ => 63,
            };
            bank.0[i] = (pick | flags << 2) as u16;
        }
        let context = Context {
            player: field_text_native::literal_buffer("RED").unwrap(),
            rival: field_text_native::literal_buffer("BLUE").unwrap(),
            female: false,
            strings: [vec![255], vec![255], vec![255]],
        };
        let mut scene = Scene::new(bank, context, 1, case["bag"] == 1, false,
            TextFlags { can_ab_speed_up: true, auto_scroll: false });
        for _ in 0..120 {
            if scene.task == Task::Top {
                break;
            }
            scene
                .frame_with_vblank(&InputState::new(), 0, false)
                .unwrap();
        }
        assert_eq!(scene.task, Task::Top);
        // Independent post-loader fixture: task0 ListMenu, optional priority0
        // arrows and priority8 main. Pixels/printer activity are separate leaves.
        scene.arrow_age = 0;
        scene.arrow_hidden = [true; 2];
        scene.take_sounds();
        scene.video.info_box(2, 2);
        let mut maps = scene.video.maps.clone();
        for (frame, (input, output)) in case["inputs"]
            .as_array()
            .unwrap()
            .iter()
            .zip(case["frames"].as_array().unwrap())
            .enumerate()
        {
            let mask = input[0].as_u64().unwrap() as u16;
            let repeat = input[1].as_u64().unwrap() as u16;
            let busy = input[2] == 1;
            // Supply the facade's explicit post-RunTextPrinters active flag
            // using a genuine printer: EOS ends now; a long stream stays active.
            let raw = if busy {
                let mut r = vec![0xbb; 500];
                r.push(255);
                r
            } else {
                vec![255]
            };
            scene.printer = Some(MailMessage::new(raw, 2, 1).unwrap());
            let mut keys = InputState::new();
            for (bit, key) in [
                (1, GbButton::A),
                (2, GbButton::B),
                (4, GbButton::Select),
                (8, GbButton::Start),
                (16, GbButton::Right),
                (32, GbButton::Left),
                (64, GbButton::Up),
                (128, GbButton::Down),
            ] {
                if mask & bit != 0 {
                    keys.press(key);
                }
            }
            scene.frame_with_vblank(&keys, repeat, false).unwrap();
            let want: Vec<i64> = output["state"]
                .as_array()
                .unwrap()
                .iter()
                .map(|n| n.as_i64().unwrap())
                .collect();
            let pic = scene.portrait.is_some() && scene.task != Task::SwitchPick;
            let slide = scene.portrait.unwrap_or_default();
            let mut got = vec![
                match scene.task {
                    Task::Top => 0,
                    Task::Flavor => 1,
                    Task::EnterPick => 2,
                    Task::ExitPick => 3,
                    Task::SwitchPick => 4,
                    Task::StartClose => 5,
                    _ => -1,
                },
                i64::from(scene.position.row),
                i64::from(scene.position.scroll),
                scene.person() as i64,
                i64::from(scene.flavor.slot),
                i64::from(scene.in_pick),
                i64::from(scene.over_cancel),
                i64::from(scene.panels),
                i64::from(scene.help_state),
                i64::from(scene.info.viewing),
                i64::from(scene.info.active),
                i64::from(scene.info_open),
                i64::from(scene.video.bg1_x),
                if pic {
                    i64::from(scene.portrait_id)
                } else {
                    -1
                },
                if pic {
                    scene.portrait_person as i64
                } else {
                    -1
                },
                if pic { i64::from(slide.x) } else { 0 },
                if pic { i64::from(slide.state) } else { 0 },
                if scene.portrait.is_some() {
                    i64::from(scene.ball_id)
                } else {
                    -1
                },
                i64::from(slide.x),
                scene.cursor.map_or(-1, i64::from),
                scene.arrows.map_or(-1, |a| i64::from(a[0])),
                scene.arrows.map_or(-1, |a| i64::from(a[1])),
            ];
            got.extend(scene.icons.map(i64::from));
            got.extend((0..6).map(|i| {
                i64::from(scene.blend[i] && scene.bank.flavors(scene.icon_person) & (1 << i) != 0)
            }));
            got.extend([i64::from(!scene.icons_visible); 6]);
            got.extend(
                scene
                    .arrow_hidden
                    .map(|b| i64::from(scene.arrows.is_some() && b)),
            );
            let mut expected = want.clone();
            expected.drain(13..15);
            assert_eq!(
                got, expected,
                "config{config} bag{} frame{frame} keys{mask} task{:?}",
                case["bag"], scene.task
            );
            for bg in 1..=2 {
                ui::update_info_box(&mut maps[bg], want[12 + bg] as i16);
                assert_eq!(
                    scene.video.maps[bg], maps[bg],
                    "config{config} frame{frame} BG{bg}"
                );
            }
            let sounds: Vec<_> = scene
                .take_sounds()
                .into_iter()
                .filter_map(|s| {
                    if let Sound::Se(id) = s {
                        Some(id)
                    } else {
                        None
                    }
                })
                .collect();
            assert_eq!(
                serde_json::json!(sounds),
                output["sounds"],
                "config{config} frame{frame} sounds"
            );
            callbacks += 1;
        }
    }
    assert!(callbacks > 2000);
}

#[test]
fn fame_sprite_phases_match_original_animation_dispatch() {
    let oracle: serde_json::Value = serde_json::from_str(include_str!(
        "../../../assets/fame_checker_native/original/sprite-cases.json"
    ))
    .unwrap();
    let context = Context {
        player: vec![255],
        rival: vec![255],
        strings: [vec![255], vec![255], vec![255]],
        female: false,
    };
    let mut scene = Scene::new(Bank([2; 16]), context, 1, true, false,
        TextFlags { can_ab_speed_up: true, auto_scroll: false });
    for _ in 0..120 {
        if scene.task == Task::Top {
            break;
        }
        scene
            .frame_with_vblank(&InputState::new(), 0, false)
            .unwrap();
    }
    assert_eq!(scene.task, Task::Top);
    // Independent animation fixture; normal input never shows the panel cursor
    // and PICK portrait simultaneously. Compare the assembled production sprites.
    scene.arrow_age = 0;
    scene.cursor = Some(scene.alloc(false));
    scene.cursor_age = 0;
    scene.portrait = Some(Slide::default());
    scene.portrait_id = scene.alloc(false);
    scene.ball_id = scene.alloc(false);
    scene.ball_angle = 0;
    for (frame, row) in oracle["animation"].as_array().unwrap().iter().enumerate() {
        scene.build_sprites();
        let sprites = &scene.video.sprites;
        let cursor = sprites.iter().find(|s| s.palette == 7).unwrap();
        assert_eq!(
            cursor.pixels,
            Scene::graphics("cursor", 32, 32, row[0].as_u64().unwrap() as usize),
            "cursor frame{frame}"
        );
        assert_eq!(
            u64::from(scene.ball_angle),
            row[1].as_u64().unwrap(),
            "affine rotation frame{frame}"
        );
        let arrows = sprites
            .iter()
            .filter(|s| s.palette == 1)
            .collect::<Vec<_>>();
        for direction in 0..2 {
            assert_eq!(
                i64::from(arrows[direction].y) - [18, 92][direction],
                row[2 + direction].as_i64().unwrap(),
                "arrow{direction} frame{frame}"
            );
        }
        assert_eq!(row[4], 256);
        assert_eq!(row[5], 256);
    }
}

#[test]
fn fame_sprite_priority_y_and_stable_ties_match_original_sort() {
    let oracle: serde_json::Value = serde_json::from_str(include_str!(
        "../../../assets/fame_checker_native/original/sprite-cases.json"
    ))
    .unwrap();
    let mut order = std::array::from_fn(|i| i as u8);
    for (frame, row) in oracle["sort"].as_array().unwrap().iter().enumerate() {
        let mut sprites = row["input"]
            .as_array()
            .unwrap()
            .iter()
            .take(20)
            .enumerate()
            .map(|(id, s)| Sprite {
                oam: id as u8,
                subpriority: s[1].as_u64().unwrap() as u8,
                invisible: false,
                x: 0,
                y: s[2].as_i64().unwrap() as i16,
                width: 1,
                height: 1,
                pixels: vec![1],
                palette: 0,
                priority: s[0].as_u64().unwrap() as u8,
                blend: false,
                affine: None,
            })
            .collect::<Vec<_>>();
        Scene::sort_sprites(&mut order, &mut sprites);
        assert_eq!(
            serde_json::json!(order.as_slice()),
            row["order"],
            "persistent sort frame{frame}"
        );
        for (slot, sprite) in sprites.iter().enumerate() {
            assert_eq!(
                order[usize::from(sprite.oam)],
                slot as u8,
                "OAM rank frame{frame}"
            );
        }
    }
}

#[test]
fn fame_empty_person_help_and_cancel_print_immediately_at_every_text_speed() {
    for speed in [1, 2, 4] {
        let context = Context {
            player: vec![255],
            rival: vec![255],
            strings: [vec![255], vec![255], vec![255]],
            female: false,
        };
        let mut scene = Scene::new(Bank::default(), context, speed, true, false,
            TextFlags { can_ab_speed_up: true, auto_scroll: false });
        for _ in 0..120 {
            if scene.task == Task::Top {
                break;
            }
            scene
                .frame_with_vblank(&InputState::new(), 0, false)
                .unwrap();
        }
        assert_eq!(scene.task, Task::Top);
        assert!(!scene.panels);
        assert_eq!(scene.help_state, 1);
        let mut input = InputState::new();
        input.press(GbButton::Down);
        scene.frame_with_vblank(&input, 128, false).unwrap();
        assert_eq!(scene.person(), 255);
        assert!(
            scene.printer.is_none(),
            "Cancel uses speed0, ignoring option {speed}"
        );
    }
}
