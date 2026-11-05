use super::*;

#[test]
fn fame_exit_matches_original_cleanup_and_final_window_dma() {
    let oracle: serde_json::Value = serde_json::from_str(include_str!(
        "../../../assets/fame_checker_native/original/exit-cases.json"
    ))
    .unwrap();
    for rows in oracle.as_array().unwrap().chunks_exact(6) {
        let people = rows[0]["people"].as_u64().unwrap() as usize;
        let pick = rows[0]["pick"] == 1;
        let mut bank = Bank::default();
        for person in 1..people {
            bank.update_pick(person, 2);
        }
        let mut scene = Scene::new(
            bank,
            Context {
                player: vec![255],
                rival: vec![255],
                female: false,
                strings: [vec![255], vec![255], vec![255]],
            },
            2,
            rows[0]["bag"] == 1,
            false,
            TextFlags::default(),
        );
        for _ in 0..120 {
            if scene.task == Task::Top {
                break;
            }
            assert!(scene
                .frame_with_vblank(&InputState::new(), 0, false)
                .unwrap());
        }
        assert_eq!(scene.task, Task::Top);
        // Same controlled post-loader closing fixture as C. Live-input exit
        // and saved-parent timing are covered by the Game integration tests.
        scene.task = Task::Closing;
        scene.printer = None;
        if pick {
            scene.in_pick = true;
            scene.portrait_person = people - 1;
            scene.portrait = Some(Slide::default());
            scene.portrait_id = scene.alloc(false);
            scene.ball_id = scene.alloc(false);
        }
        scene.build_sprites();
        scene.vblank(true);
        for id in 0..4 {
            scene.video.fill_window(id, id as u8 + 1);
            scene.video.copy_window(id, false);
        }
        scene.video.vblank(16);
        scene.fade = PaletteFade::begin(0, 0, 16, FadeColor::Black, false);
        for (stage, row) in rows[..3].iter().enumerate() {
            if stage == 1 {
                while scene.fade.active() {
                    scene.fade.tick();
                }
            }
            if stage < 2 {
                let keep = scene.frame(&InputState::new(), 0, false).unwrap();
                assert_eq!(keep, stage == 0);
            } else {
                scene.vblank(true);
            }
            let observed = scene.video.exit_snapshot();
            for (key, value) in observed.as_object().unwrap() {
                assert_eq!(
                    value, &row[key],
                    "scenario {} stage{stage}: {key}",
                    row["scenario"]
                );
            }
            assert_eq!(
                scene.allocated.iter().filter(|&&v| v).count(),
                row["sprites"].as_u64().unwrap() as usize
            );
            if stage > 0 {
                assert!(
                    scene.portrait.is_none() && scene.arrows.is_none() && scene.cursor.is_none()
                );
                assert!(scene.printer.is_none());
                assert!(scene.icons.iter().all(|&id| id == 255));
            }
        }
    }
}
