use super::*;
use dotzuki_renderer::input::GbButton;
use firered_data::maps::GameMap;

fn map() -> CreditsMapScene {
    CreditsMapScene::new(GameMap::load("IndigoPlateau_Exterior").unwrap(), 0, 0)
}

#[test]
fn credits_roll_all_83598_original_c_callbacks_match_control_tasks_and_animation() {
    // Independent executable host-004 compiles the complete original RollCredits,
    // CB2_Credits, mon scene, character task, sprite animators and palette fade.
    // Six full runs: both genders, released / A-new every callback / B-new every
    // callback. The original graphics/DMA leaf is zero-busy in this host, exactly
    // the synchronous software decoder's leaf used here. This does not claim
    // host CameraMove's leaf or software DMA timing is original ROM pixel proof.
    const TRACE: &str =
        include_str!("../../../../assets/recreation-credits-roll/oracle/host-004/trace.csv");
    let mut current = -1;
    let mut roll = CreditsRoll::new(false, map());
    let mut rows = 0;
    let mut runs = 0;
    let mut cries = Vec::new();
    let mut field_frames = 0;
    let mut seen_maps = [false; 13];
    let mut seen_mons = [false; 4];
    let mut count = [0usize; 6];
    for line in TRACE.lines().skip(1) {
        let values = line
            .split(',')
            .map(|v| v.parse::<i64>().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(values.len(), 35);
        let scenario = values[1];
        if current != scenario {
            if current >= 0 {
                assert!(roll.done);
                assert_eq!(cries, [6, 3, 9, 25]);
                assert!(seen_maps.iter().all(|x| *x));
                assert!(seen_mons.iter().all(|x| *x));
            }
            current = scenario;
            roll = CreditsRoll::new(scenario & 1 != 0, map());
            cries.clear();
            field_frames = 0;
            seen_maps = [false; 13];
            seen_mons = [false; 4];
            runs += 1;
        }
        assert_eq!(
            roll.callback, values[2] as u64,
            "before original callback {line}"
        );
        let pressed = match scenario / 2 {
            1 => GbButton::A.bit_mask(),
            2 => GbButton::B.bit_mask(),
            _ => 0,
        };
        let active = roll.tick(&InputState::from_explicit_channels(pressed, 0, pressed));
        if roll.last_result == 1 && roll.parity & 1 == 0 {
            field_frames += 1;
        }
        cries.extend(roll.take_cries());
        let state = roll.debug_state();
        let actual = [
            state["mainseqno"].as_i64().unwrap(),
            state["subseqno"].as_i64().unwrap(),
            state["timer"].as_i64().unwrap(),
            state["scrcmdidx"].as_i64().unwrap(),
            i64::from(roll.can_speed_through),
            state["which"].as_i64().unwrap(),
            i64::from(roll.overworld_sequence),
            i64::from(roll.parity),
            state["map"]["loader"].as_i64().unwrap(),
            i64::from(state["fade_active"].as_bool().unwrap()),
            i64::from(roll.mon_timer),
        ];
        let expected = [
            values[3], values[4], values[5], values[6], values[7], values[8], values[9],
            values[10], values[11], values[12], values[17],
        ];
        assert_eq!(actual, expected, "original control state {line}");
        let character = roll
            .character
            .as_ref()
            .map(|c| {
                [
                    i64::from(c.x),
                    i64::from(c.y),
                    i64::from(c.character_anim.command),
                    i64::from(c.character_anim.delay),
                    i64::from(c.ground_anim.command),
                    i64::from(c.ground_anim.delay),
                    i64::from(c.move_command),
                ]
            })
            .unwrap_or([-999, -999, -1, -1, -1, -1, -1]);
        assert_eq!(
            character,
            values[24..31],
            "original RunTasks / AnimateSprites {line}"
        );
        if let SceneVisual::Mon(mon) = roll.visual.scene {
            assert_eq!(
                i64::from(mon.scale_q8),
                values[31],
                "original affine control {line}"
            );
        }
        assert_eq!(
            cries.len() as i64,
            values[32],
            "each mon's original one cry {line}"
        );
        assert_eq!(
            field_frames, values[33],
            "ret1 alone is insufficient: old odd byte gates overworld callback {line}"
        );
        assert_eq!(
            !active,
            values[34] != 0,
            "original SoftReset return2 {line}"
        );
        if roll.phase == Phase::Exec && roll.can_speed_through && roll.closing.is_none() {
            seen_maps[usize::from(roll.which)] = true;
        }
        if roll.phase == Phase::MonShow {
            seen_mons[usize::from(roll.which)] = true;
        }
        rows += 1;
        count[scenario as usize] += 1;
    }
    assert_eq!(rows, 83598);
    assert_eq!(runs, 6);
    assert!(roll.done);
    assert_eq!(cries, [6, 3, 9, 25]);
    assert!(seen_maps.iter().all(|x| *x));
    assert!(seen_mons.iter().all(|x| *x));
    assert_eq!(count, [14133, 14133, 13533, 13533, 14133, 14133]);
}

#[test]
fn credits_roll_initial_window_and_committed_text_follow_native_copy_boundaries() {
    let mut roll = CreditsRoll::new(false, map());
    let input = InputState::new();
    roll.tick(&input);
    assert_eq!(roll.visual.window, Some(WindowVisual::credits(79, 81)));
    roll.tick(&input);
    assert_eq!(roll.visual.bldy, 10);
    for _ in 0..43 {
        roll.tick(&input);
    }
    assert_eq!(roll.phase, Phase::OpenWindow);
    assert_eq!(roll.visual.window, Some(WindowVisual::credits(36, 124)));
    roll.tick(&input);
    assert_eq!(roll.phase, Phase::LoadInitialPlayer);
    roll.tick(&input);
    assert_eq!(roll.character.as_ref().unwrap().x, 271);
    assert_eq!(roll.timer, 100);
    for _ in 0..100 {
        roll.tick(&input);
        assert_eq!(roll.visual.text, TextVisual::Empty);
    }
    roll.tick(&input);
    assert_eq!(roll.visual.text, TextVisual::TitleStaff);
    assert_eq!(roll.timer, 360);
    // Set a previous committed VRAM window. Source PRINT clears the CPU buffer
    // and builds two printers with speed -1; only CopyWindowToVram commits it.
    roll.phase = Phase::Exec;
    roll.script_index = 1;
    roll.timer = 0;
    roll.can_speed_through = true;
    roll.visual.text = TextVisual::Entry(41);
    roll.palettes.reset_control();
    roll.tick(&input);
    assert_eq!(roll.phase, Phase::PrintHeader);
    assert_eq!(roll.visual.text, TextVisual::Entry(41));
    while roll.phase == Phase::PrintHeader {
        roll.tick(&input);
        assert_eq!(roll.visual.text, TextVisual::Entry(41));
    }
    assert!(roll.header_built);
    assert!(!roll.names_built);
    roll.tick(&input);
    assert_eq!(roll.phase, Phase::CommitText);
    assert!(roll.names_built);
    assert_eq!(roll.visual.text, TextVisual::Entry(41));
    roll.tick(&input);
    assert_eq!(roll.phase, Phase::Exec);
    assert_eq!(roll.visual.text, TextVisual::Entry(0));
    assert_eq!(roll.timer, 300);
}

#[test]
fn credits_roll_selected_palette_banks_and_busy_refusal_preserve_player_and_ground() {
    let mut palettes = Palettes::new();
    assert!(palettes.begin(MAP_PALETTES, 0, 0, 16));
    let mut calls = 0;
    while palettes.active() {
        assert!(
            !palettes.begin(TEXT_PALETTE, 0, 16, 0),
            "BeginNormalPaletteFade must refuse global active owner"
        );
        palettes.tick();
        calls += 1;
        assert!(calls < 40);
        assert_eq!(
            (palettes.banks.obj[14], palettes.banks.obj[15]),
            (0, 0),
            "mask3fffffff excludes credits OBJ14 and15"
        );
    }
    assert_eq!(
        palettes.mask, 0,
        "native selectedPalettes clears on landing OBJ pass"
    );
    assert_eq!(palettes.banks.bg, [16; 16]);
    assert_eq!(&palettes.banks.obj[..14], &[16; 14]);
    assert!(palettes.begin(TEXT_PALETTE, 0, 16, 0));
    while palettes.active() {
        palettes.tick();
    }
    assert_eq!(palettes.banks.bg[15], 0);
    assert_eq!(&palettes.banks.bg[..15], &[16; 15]);
    palettes.load_obj(14);
    palettes.load_obj(15);
    palettes.load_bg(0);
    assert_eq!(
        (
            palettes.banks.bg[0],
            palettes.banks.obj[14],
            palettes.banks.obj[15]
        ),
        (0, 0, 0)
    );
}

#[test]
fn credits_roll_first_end_command_delegates_without_extra_callback_and_keeps_live_task() {
    let mut roll = CreditsRoll::closing_entry_for_test(true, map());
    let input = InputState::new();
    assert_eq!(roll.page(), 63);
    assert_eq!(roll.character.as_ref().unwrap().x, 208);
    assert!(roll.tick(&input));
    let end = roll.closing.as_ref().unwrap().debug_state();
    assert_eq!(end["callback"], 1);
    assert_eq!(end["timer"], 224);
    assert_eq!(roll.page(), 64);
    assert_eq!(roll.debug_state()["mainseqno"], 15);
    assert_eq!(roll.debug_state()["subseqno"], 1);
    assert_eq!(roll.character.as_ref().unwrap().x, 207);
    assert_eq!(roll.character.as_ref().unwrap().kind, CharacterKind::Leaf);
    let mut previous = 207;
    let mut callbacks = 0;
    while roll.debug_state()["mainseqno"] == 15 {
        roll.tick(&input);
        callbacks += 1;
        assert!(callbacks < 100);
        let x = roll.character.as_ref().unwrap().x;
        if roll.debug_state()["mainseqno"] == 15 {
            assert_eq!(x, previous - 1);
        } else {
            assert_eq!(x, previous);
        }
        previous = x;
    }
    assert_eq!(roll.debug_state()["mainseqno"], 16);
    assert!(roll.character.is_some());
    assert!(!roll.window_active);
    roll.tick(&input);
    assert!(
        roll.character.is_none(),
        "original closing load0 ResetTasks and ResetSpriteData"
    );
    assert_eq!(roll.closing.as_ref().unwrap().debug_state()["page"], 0);
}

#[test]
fn credits_roll_mon_init_has_palette_backdrop_without_forced_blank_or_visible_bgs() {
    let mut roll = CreditsRoll::new(false, map());
    roll.phase = Phase::MonShow;
    roll.which = 2;
    roll.mon_scene();
    assert_eq!(
        roll.visual.scene,
        SceneVisual::Mon(MonVisual {
            which: 2,
            bg0: false,
            bg1: false,
            bg2: false,
            windows: 0,
            scale_q8: 0
        })
    );
    assert!(roll.visual.window.is_none());
    assert_eq!(roll.visual.bldy, 0);
    roll.mon_scene();
    assert_eq!(roll.mon_visual_mut().windows, 1);
    roll.mon_scene();
    assert!(roll.mon_visual_mut().bg0);
    assert!(roll.mon_visual_mut().bg2);
    assert!(!roll.mon_visual_mut().bg1);
}
