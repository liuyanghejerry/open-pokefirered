use super::*;

fn original_bank(meta: &[i64]) -> Vec<Option<HallOfFameTeam>> {
    (0..meta[1] as usize)
        .map(|team_index| {
            let mut team = HallOfFameTeam::default();
            for slot in 0..meta[2] as usize {
                // host-003's legal native ordinal sequence skips the unused old
                // Unown slots252..276. This is not national dex numbering.
                let ordinal = 1 + (team_index * 7 + slot) % 386;
                team.mons[slot] = HallOfFameMon {
                    species: if meta[4] != 0 && slot + 1 == meta[2] as usize {
                        412
                    } else if ordinal <= 251 {
                        ordinal as u16
                    } else {
                        ordinal as u16 + 25
                    },
                    ot_id: 0x1234_0000 + team_index as u32,
                    personality: 0x5678_0000 + slot as u32,
                    level: 30 + (team_index % 70) as u8,
                    nickname: [0xff; 10],
                };
            }
            Some(team)
        })
        .collect()
}
fn native_stage(view: &HallOfFamePc) -> i64 {
    match view.phase {
        Phase::Init(n) => i64::from(n),
        Phase::Copy => 6,
        Phase::Draw => 7,
        Phase::Info => 8,
        Phase::Input => 9,
        Phase::ExitPalette => 10,
        Phase::Exit => 11,
        Phase::Corrupt => 12,
        Phase::CorruptInput => 13,
        Phase::ReturnField | Phase::Done => 14,
        _ => -1,
    }
}
fn begin_native(number: u16) -> HallOfFamePc {
    let mut view = HallOfFamePc::new(number);
    view.phase = Phase::Init(0);
    view
}

#[test]
fn hof_pc_original_c_all91_safe_cases_8657_callbacks_match_tasks_crt_input_and_effects() {
    // Independent host-003 executes complete CB2_InitHofPC/CB2_HofIdle,
    // Task_HofPC_* and pc_screen_effect.c bodies under original task.c linked
    // scheduling. Graphics DMA leaf0/2 is controlled, not claimed ROM timing.
    // Case91 is the separately documented native empty-bank underflow; it
    // stops before unsafe Draw and belongs to the safety test below.
    const CASES: &str =
        include_str!("../../../../assets/recreation-hof-viewer/oracle/host-003/cases.csv");
    const TRACE: &str =
        include_str!("../../../../assets/recreation-hof-viewer/oracle/host-003/controller.csv");
    let cases = CASES
        .lines()
        .skip(1)
        .map(|line| {
            line.split(',')
                .map(|n| n.parse::<i64>().unwrap())
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    assert_eq!(cases.len(), 92);
    let mut current = -1;
    let mut view = begin_native(0);
    let mut bank = Vec::new();
    let (mut plays, mut stops, mut polls, mut playing, mut volume, mut reads) =
        (0, 0, 0, false, -1, 0);
    let (mut printed, mut text_updates, mut creates, mut last_bar_kind, mut last_bar_number) =
        (0, 0, 0, 0, 0);
    let (mut rows, mut runs) = (0, 0);
    for line in TRACE.lines().skip(1) {
        let v = line
            .split(',')
            .map(|n| n.parse::<i64>().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(v.len(), 44);
        if v[0] == 91 {
            continue;
        }
        let meta = &cases[v[0] as usize];
        if current != v[0] {
            if current >= 0 {
                assert_eq!(view.owner(), Owner::ReturnField);
                assert_eq!(reads, 1, "one high-level bank request per viewer entry");
            }
            current = v[0];
            view = begin_native(meta[3] as u16);
            view.controlled_background_busy = meta[6] as u8;
            bank = original_bank(meta);
            plays = 0;
            stops = 0;
            polls = 0;
            playing = false;
            volume = -1;
            reads = 0;
            printed = 0;
            text_updates = 0;
            creates = 0;
            last_bar_kind = 0;
            last_bar_number = 0;
            runs += 1;
        }
        assert_eq!(native_stage(&view), v[3], "native before {line}");
        assert_eq!(view.callback, v[1] as u64);
        view.tick(&InputState::from_explicit_channels(
            v[2] as u16,
            0,
            v[2] as u16,
        ));
        for effect in view.take_effects() {
            match effect {
                Effect::ReadBank => {
                    reads += 1;
                    view.provide_bank(if meta[5] == 0 {
                        Ok(bank.clone())
                    } else {
                        Err(format!("controlled original read failure{}", meta[5]))
                    });
                }
                Effect::StopCryAndClear => {
                    stops += 1;
                    playing = false;
                }
                Effect::PlayCry(_) => {
                    plays += 1;
                    playing = true;
                }
                Effect::ExitCryCleanup => {
                    polls += 1;
                    if playing {
                        stops += 1;
                        playing = false;
                        volume = 256;
                    }
                }
                Effect::ReturnToField => {}
            }
        }
        assert_eq!(native_stage(&view), v[4], "native after {line}");
        let has_task = (6..14).contains(&v[4]);
        let actual = if has_task {
            [
                view.team_index as i64,
                i64::from(view.number),
                view.mon_index as i64,
                view.mon_count as i64,
            ]
        } else {
            [-1; 4]
        };
        assert_eq!(
            actual,
            [v[7], v[8], v[9], v[10]],
            "native task data0/1/2/4 {line}"
        );
        assert_eq!(
            i64::from(view.selected_palettes),
            v[11],
            "selected palette complement {line}"
        );
        let mut priorities = [-1; 6];
        if has_task && view.sprites_visible {
            for (slot, value) in priorities.iter_mut().take(view.mon_count).enumerate() {
                *value = if view.selected == Some(slot) { 0 } else { 1 };
            }
        }
        assert_eq!(priorities,v[12..18],"original sprite priorities, including the blank callback when A destroys a team {line}");
        if v[3] == 8 {
            printed = i64::from(view.mon_info.unwrap().species);
            text_updates += 1;
        }
        if v[3] == 7 {
            creates += view.mon_count as i64;
        }
        assert_eq!(
            [printed, plays, stops, polls, i64::from(playing), volume,],
            [v[18], v[19], v[20], v[21], v[22], v[23]],
            "original committed text and audio call order {line}"
        );
        // ReadBank models one LoadGameSave request. The C leaf's `reads`
        // column instead counts ReadFlash sectors: normal/second checksum
        // failure read both sectors; first signature failure reads one;
        // absent flash reads none. This adapter is not a physical flash API.
        assert!(reads <= 1, "bank request must not repeat {line}");
        let source_sectors_per_request = match meta[5] {
            0 | 2 => 2,
            1 => 1,
            3 => 0,
            other => panic!("unexpected controlled flash failure {other}"),
        };
        assert_eq!(
            reads * source_sectors_per_request,
            v[24],
            "source physical-sector observations versus one logical bank request {line}"
        );
        if v[3] == 7 {
            last_bar_kind = i64::from(view.team_index != 0);
            last_bar_number = i64::from(view.number);
        }
        if v[3] == 12 {
            last_bar_kind = 2;
        }
        assert_eq!([last_bar_kind,last_bar_number,text_updates],[v[25],v[26],v[27]],"native top bar and member info commit, retaining leaf observations after window release {line}");
        let crt = view.crt.as_ref().filter(|effect| effect.active);
        let actual = crt
            .map(|effect| {
                [
                    if effect.turn_on { 1 } else { 2 },
                    i64::from(effect.state),
                    i64::from(effect.left),
                    i64::from(effect.right),
                    i64::from(effect.top),
                    i64::from(effect.bottom),
                ]
            })
            .unwrap_or([0, -1, -1, -1, -1, -1]);
        assert_eq!(actual,v[28..34],"original CRT includes immediate Begin plus newly-created same-priority task traversal {line}");
        let crt_visual = view.crt.map(|effect| effect.visual).unwrap_or_default();
        assert_eq!(
            crt_visual.window.is_some(),
            v[34] & 0x2000 != 0,
            "source DISPCNT_WIN0_ON {line}"
        );
        assert_eq!(
            i64::from(crt_visual.lighten),
            v[36],
            "source BLDY white line effect {line}"
        );
        assert_eq!(
            view.owner() == Owner::ReturnField,
            v[40] != 0,
            "original field ownership return {line}"
        );
        assert_eq!(
            creates, v[43],
            "exactly one creation per nonempty record slot {line}"
        );
        rows += 1;
    }
    assert_eq!(runs, 91);
    assert_eq!(rows, 8657);
    assert_eq!(view.owner(), Owner::ReturnField);
    assert_eq!(reads, 1, "one high-level bank request for final case");
}

#[test]
fn hof_pc_entry_fade_keeps_field_owner_through_original_half_bank_and_finishing_tail() {
    let mut view = HallOfFamePc::new(12);
    assert_eq!(view.owner(), Owner::FieldPrefix);
    assert_eq!(view.field_fade_coeffs(), (0, 0));
    let mut original = PaletteFade::begin(0, 0, 16, FadeColor::Black, false);
    let mut callbacks = 0;
    while original.active() {
        view.field_callback();
        original.tick();
        callbacks += 1;
        assert_eq!(
            view.owner(),
            Owner::FieldPrefix,
            "last active fade callback is still the field callback"
        );
        assert_eq!(
            view.field_fade_coeffs(),
            (original.bg_coeff(), original.obj_coeff())
        );
        assert!(callbacks < 40);
    }
    assert_eq!(view.field_fade_coeffs(), (16, 16));
    view.field_callback();
    assert_eq!(view.phase, Phase::Init(0));
    assert!(
        !view.bg_visible,
        "SetMainCallback2 does not run new CB2 on the old field callback"
    );
    view.tick(&InputState::new());
    assert_eq!(view.phase, Phase::Init(1));
}

fn loaded(bank: Vec<Option<HallOfFameTeam>>) -> HallOfFamePc {
    let mut view = begin_native(999);
    view.phase = Phase::AwaitBank;
    view.provide_bank(Ok(bank));
    view
}

#[test]
fn hof_pc_safe_empty_unknown_sparse_and_invalid_records_never_fabricate_identity_or_panic() {
    let good = original_bank(&[0, 1, 2, 7, 0, 0, 0, 0])[0].unwrap();
    let mut sparse = good;
    sparse.mons[3] = sparse.mons[1];
    sparse.mons[1] = HallOfFameMon::EMPTY;
    let mut invalid = good;
    invalid.mons[0].species = 511;
    let mut invalid_level = good;
    invalid_level.mons[0].level = 255;
    for bank in [
        vec![],
        vec![Some(HallOfFameTeam::default())],
        vec![None],
        vec![Some(sparse)],
        vec![Some(invalid)],
        vec![Some(invalid_level)],
    ] {
        let preserved = bank.clone();
        let mut view = loaded(bank);
        let accepted_for_draw = view.phase == Phase::Draw;
        if accepted_for_draw {
            view.tick(&InputState::new());
            assert_eq!(
                view.bank, preserved,
                "semantic rejection does not normalize or replace snapshot bytes"
            );
        }
        assert_eq!(view.phase, Phase::Corrupt);
        assert!(!view.sprites_visible);
        assert!(view.mon_info.is_none());
        assert!(
            view.take_effects().is_empty(),
            "no cry, write or made-up record effect"
        );
        view.tick(&InputState::new());
        assert_eq!(view.phase, Phase::CorruptInput);
        assert!(view.corrupt_dialog);
        for key in [GbButton::B, GbButton::Start, GbButton::Down] {
            let mut input = InputState::new();
            input.press(key);
            view.tick(&input);
            assert_eq!(
                view.phase,
                Phase::CorruptInput,
                "source corrupted screen accepts only A"
            );
        }
        let mut input = InputState::new();
        input.press(GbButton::A);
        view.tick(&input);
        assert_eq!(view.phase, Phase::ExitPalette);
    }
}

#[test]
fn hof_pc_new_team_and_member_info_are_committed_on_different_original_callbacks() {
    let bank = original_bank(&[0, 2, 2, 80, 1, 0, 0, 0]);
    let latest = bank[1].unwrap();
    let older = bank[0].unwrap();
    let mut view = loaded(bank.clone());
    view.tick(&InputState::new());
    assert_eq!(view.phase, Phase::Info);
    assert!(view.selected.is_none());
    assert!(view.mon_info.is_none());
    view.tick(&InputState::new());
    assert_eq!(view.mon_info, Some(latest.mons[0]));
    assert_eq!(view.selected, Some(0));
    assert_eq!(view.take_effects().len(), 2);
    let mut down = InputState::new();
    down.press(GbButton::Down);
    view.tick(&down);
    assert_eq!(view.mon_index, 1);
    assert_eq!(view.selected, Some(0));
    assert_eq!(view.mon_info, Some(latest.mons[0]));
    view.tick(&InputState::new());
    assert_eq!(view.mon_info, Some(latest.mons[1]));
    assert_eq!(view.selected, Some(1));
    assert!(
        view.take_effects().is_empty(),
        "selecting egg neither stops previous cry nor starts a new cry"
    );
    let mut a = InputState::new();
    a.press(GbButton::A);
    view.tick(&a);
    assert!(!view.sprites_visible);
    assert_eq!(view.mon_info, Some(latest.mons[1]));
    view.tick(&InputState::new());
    assert!(view.sprites_visible);
    assert!(view.selected.is_none());
    assert_eq!(view.mon_info, Some(latest.mons[1]));
    view.tick(&InputState::new());
    assert_eq!(view.mon_info, Some(older.mons[0]));
    assert_eq!(view.number, 998);
    assert_eq!(
        view.bank, bank,
        "viewing never changes any stored team or nickname byte"
    );
}

#[test]
fn hof_pc_source_sentinel_caps_fifty_and_counter_is_independent_and_saturates_at_zero() {
    let bank = original_bank(&[0, 50, 1, 0, 0, 0, 0, 0]);
    let mut view = loaded(bank.clone());
    assert_eq!((view.team_index, view.number), (49, 999));
    view.number = 0;
    view.tick(&InputState::new());
    view.tick(&InputState::new());
    let mut a = InputState::new();
    a.press(GbButton::A);
    view.tick(&a);
    assert_eq!((view.team_index, view.number), (48, 0));
    let mut sentinel = bank;
    sentinel[4] = Some(HallOfFameTeam::default());
    let view = loaded(sentinel);
    assert_eq!(
        view.team_index, 3,
        "native scan stops at first mon0.speciesNONE, ignoring later bytes"
    );
}
