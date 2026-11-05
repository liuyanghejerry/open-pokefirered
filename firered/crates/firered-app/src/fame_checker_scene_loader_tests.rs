use super::*;

fn scene(people: usize) -> Scene {
    let mut bank = Bank::default();
    for person in 1..people {
        bank.update_pick(person, 2);
    }
    Scene::new(
        bank,
        Context {
            player: field_text_native::literal("RED").unwrap(),
            rival: field_text_native::literal("BLUE").unwrap(),
            strings: [vec![255], vec![255], vec![255]],
            female: false,
        },
        2,
        true,
        false,
        TextFlags::default(),
    )
}

#[test]
fn fame_loader_matches_original_stage_dma_and_palette_trace() {
    let rows: serde_json::Value = serde_json::from_str(include_str!(
        "../../../assets/fame_checker_native/original/loader-cases.json"
    ))
    .unwrap();
    let mut s = scene(1);
    let mut scenario = u64::MAX;
    for row in rows.as_array().unwrap() {
        if row["scenario"].as_u64().unwrap() != scenario {
            scenario = row["scenario"].as_u64().unwrap();
            s = scene(row["people"].as_u64().unwrap() as usize);
        }
        s.video.hold_dma = row["hold"] == 1;
        s.vblank(true);
        if row["drain_only"] == 0 {
            assert!(s.frame(&InputState::new(), 0, false).unwrap());
        }
        let stage = match s.task {
            Task::Load(n) => n,
            Task::WaitFade => 8,
            _ => panic!("unexpected loader task"),
        };
        assert_eq!(
            serde_json::json!(stage),
            row["stage"],
            "scenario {scenario} frame {}",
            row["frame"]
        );
        let observed = s.video.loader_snapshot();
        for (key, value) in observed.as_object().unwrap() {
            assert_eq!(
                value, &row[key],
                "scenario {scenario} frame {}: {key}",
                row["frame"]
            );
        }
        assert_eq!(
            s.icons.iter().filter(|&&id| id != 255).count(),
            row["icons"].as_u64().unwrap() as usize
        );
        assert_eq!(
            usize::from(s.arrows.is_some()) * 2,
            row["arrows"].as_u64().unwrap() as usize
        );
    }
}

#[test]
fn fame_loader_waits_for_bg_tiles_without_queuing_map_dma() {
    let mut s = scene(1);
    for _ in 0..4 {
        assert!(s.frame_with_vblank(&InputState::new(), 0, false).unwrap());
    }
    assert_eq!(s.task, Task::Load(4));
    assert_eq!(s.video.loader_snapshot()["pending_bg"], 1);
    assert_eq!(
        s.video.loader_snapshot()["pending_maps"],
        0,
        "original case 3 queues tiles only"
    );
    s.video.hold_dma = true;
    for _ in 0..3 {
        assert!(s.frame_with_vblank(&InputState::new(), 0, false).unwrap());
        assert_eq!(s.task, Task::Load(4));
        assert_eq!(s.video.loader_snapshot()["published_maps"], 0);
    }
    s.video.hold_dma = false;
    assert!(s.frame_with_vblank(&InputState::new(), 0, false).unwrap());
    assert_eq!(s.task, Task::Load(5));
    assert_eq!(s.video.loader_snapshot()["pending_maps"], 14);
    assert_eq!(s.video.loader_snapshot()["published_maps"], 0);
    s.vblank(true);
    assert_eq!(s.video.loader_snapshot()["published_maps"], 14);
}
