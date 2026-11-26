use super::*;

#[test]
fn teachy_camera640_callbacks_match_original_c_helper_counter_and_pan() {
    let csv = include_str!("../../../../../assets/recreation-teachy-tv/oracle/battle-camera-001/camera.csv");
    let mut camera = TeachyCamera::default();
    let mut count = 0;
    for line in csv.lines().skip(1) {
        let r: Vec<i32> = line.split(',').map(|s| s.parse().unwrap()).collect();
        if r[1] == 0 {
            camera = TeachyCamera::default();
        }
        let sample = |position| {
            Some(CameraSample {
                helper_id: 2,
                followed_id: if r[0] == 0 { 0 } else { 3 },
                position,
            })
        };
        let before = (r[3] as i16, r[4] as i16);
        let after = (r[5] as i16, r[6] as i16);
        match r[2] {
            1 => camera.retarget(sample(before)),
            2 => camera.reset_ground(),
            3 => camera.new_helper(),
            _ => {}
        }
        camera.begin_callback(sample(before));
        camera.finish_callback(sample(after));
        assert_eq!(camera.pixels, (r[9] as u8, r[10] as u8), "counter {line}");
        assert_eq!(
            camera.ground_offset((r[7] as i16, r[8] as i16)),
            Some((r[11] as i16, r[12] as i16)),
            "ground {line}"
        );
        count += 1;
    }
    assert_eq!(count, 640);
}

#[test]
fn teachy_camera_connection_rebases_helper_positions_without_resetting_native_counters() {
    let sample = |x| {
        Some(CameraSample {
            helper_id: 2,
            followed_id: 0,
            position: (x, 100),
        })
    };
    let mut camera = TeachyCamera::default();
    camera.begin_callback(sample(40));
    camera.finish_callback(sample(40));
    camera.begin_callback(sample(40));
    camera.finish_callback(sample(44));
    assert_eq!(camera.pixels.0, 4);
    camera.begin_callback(sample(44));
    camera.rebase((-640, 0));
    camera.finish_callback(sample(-595));
    assert_eq!(
        camera.pixels.0, 5,
        "a connection basis shift is not 640px of camera movement"
    );
    camera.retarget(sample(3000));
    assert_eq!(camera.pixels.0, 5, "retarget keeps the BG counter");
    camera.begin_callback(sample(3000));
    camera.finish_callback(sample(3002));
    assert_eq!(camera.pixels.0, 7);
    camera.reset_ground();
    assert_eq!(camera.ground_offset((0, 32)), Some((0, 40)));
}

#[test]
fn teachy_camera_missing_sprite_ram_is_unknown_instead_of_world_position_fallback() {
    let sample = Some(CameraSample {
        helper_id: 2,
        followed_id: 0,
        position: (100, 50),
    });
    let mut camera = TeachyCamera::default();
    camera.begin_callback(sample);
    camera.finish_callback(sample);
    camera.begin_callback(sample);
    camera.finish_callback(None);
    assert!(camera.ground_offset((0, 0)).is_none());
    camera.reset_ground();
    assert_eq!(camera.ground_offset((0, 0)), Some((0, 8)));
}
