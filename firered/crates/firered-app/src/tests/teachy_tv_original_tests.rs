use super::*;

#[derive(Default)]
struct Services {
    se: i64,
    music: i64,
    noise: i64,
    grass: i64,
    text: i64,
    printers: i64,
    transitions: i64,
    prepare: i64,
    bag: i64,
    restore: i64,
}
impl Services {
    fn apply(&mut self, effects: Vec<Effect>) {
        for effect in effects {
            match effect {
                Effect::Graphics(GraphicsOp::StaticNoise) => self.noise += 312,
                Effect::Graphics(GraphicsOp::SpawnGrass { .. }) => self.grass += 1,
                Effect::PlaySe(5) => self.se += 1,
                Effect::PlayMusic(id) => self.music = i64::from(id),
                Effect::PlayMapMusic => self.music = 65535,
                Effect::StartText(symbol) => {
                    let texts = [
                        "gTeachyTvText_PokedudeSaysHello",
                        "gTeachyTvText_BattleScript1",
                        "gTeachyTvText_StatusScript1",
                        "gTeachyTvText_MatchupsScript1",
                        "gTeachyTvText_CatchingScript1",
                        "gTeachyTvText_TMsScript1",
                        "gTeachyTvText_RegisterScript1",
                        "gTeachyTvText_BattleScript2",
                        "gTeachyTvText_StatusScript2",
                        "gTeachyTvText_MatchupsScript2",
                        "gTeachyTvText_CatchingScript2",
                        "gTeachyTvText_TMsScript2",
                        "gTeachyTvText_RegisterScript2",
                    ];
                    self.text = texts.iter().position(|&s| s == symbol).unwrap() as i64 + 1;
                }
                Effect::RunTextPrinters => self.printers += 1,
                Effect::StartBattleTransition(_) => self.transitions += 1,
                Effect::PrepareBattle(_) => self.prepare += 1,
                Effect::StartBagDemo(_) => self.bag += 1,
                Effect::RestorePlayerParty => self.restore += 1,
                _ => {}
            }
        }
    }
}

/// This replay does not derive expectations from the Rust implementation.
/// Its rows are emitted by the independently compiled original C functions;
/// completion of text printing/decompression/transition is a controlled input.
#[test]
fn original_c_all_six_programs_3193_cases_403820_callback_and_vblank_rows() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../assets/recreation-teachy-tv/oracle/controller-host-001/trace-a.csv");
    let csv = std::fs::read_to_string(path).unwrap();
    let mut controller = TeachyTv::new(false, ReturnTo::Bag);
    let mut services = Services::default();
    let mut rows = 0;
    let mut cases = 0;
    for line in csv.lines().skip(1) {
        let c: Vec<i64> = line.split(',').map(|v| v.parse().unwrap()).collect();
        assert_eq!(c.len(), 46, "trace schema {line}");
        let effects = match c[2] {
            0 => {
                controller = TeachyTv::new(
                    c[3] != 0,
                    if c[4] != 0 {
                        ReturnTo::Field
                    } else {
                        ReturnTo::Bag
                    },
                );
                services = Services::default();
                cases += 1;
                vec![]
            }
            1 => {
                let input = Inputs {
                    new_keys: c[5] as u16,
                    repeated_keys: c[6] as u16,
                    temp_tile_buffers_busy: c[7] != 0,
                    text_printer_active: c[8] != 0,
                    battle_transition_done: c[9] != 0,
                };
                let wants_printer = controller.wants_text_printer(input.new_keys);
                let effects = controller.callback(input);
                assert_eq!(
                    wants_printer,
                    effects.contains(&Effect::RunTextPrinters),
                    "printer dispatch case{} step{}",
                    c[0],
                    c[1]
                );
                effects
            }
            2 => controller.vblank(),
            3 => controller.resume(c[10] != 0),
            action => panic!("unknown C action {action}"),
        };
        services.apply(effects);
        let s = controller.snapshot();
        let got = [
            s.callback as i64,
            s.task as i64,
            i64::from(s.mode),
            s.course as i64,
            i64::from(s.scroll),
            i64::from(s.command),
            i64::from(s.row),
            i64::from(s.host_x),
            i64::from(s.host_y),
            i64::from(s.host_anim),
            i64::from(s.host_visible),
            i64::from(s.map_x),
            i64::from(s.map_y),
            i64::from(s.grass_lo),
            i64::from(s.grass_hi),
            i64::from(s.grass_dx),
            i64::from(s.grass_dy),
            i64::from(s.grass_disabled),
            i64::from(s.fade_active),
            i64::from(s.fade_bg),
            i64::from(s.fade_obj),
            i64::from(s.visible_fade_bg),
            i64::from(s.visible_fade_obj),
            services.se,
            services.music,
            services.noise,
            services.grass,
            services.text,
            services.printers,
            services.transitions,
            services.prepare,
            services.bag,
            services.restore,
            i64::from(s.timer),
            i64::from(s.transition_state),
        ];
        assert_eq!(
            got.as_slice(),
            &c[11..],
            "original C case{} step{} action{}",
            c[0],
            c[1],
            c[2]
        );
        rows += 1;
    }
    assert_eq!((cases, rows), (3193, 403820));
}

#[test]
fn text_leaf_is_called_only_by_its_native_command_and_b_cancels_first() {
    let mut c = TeachyTv::new(true, ReturnTo::Bag);
    c.state.callback = Callback::Active;
    c.state.task = Task::Cluster;
    for course in [
        Course::Battle,
        Course::Status,
        Course::Matchups,
        Course::Catching,
        Course::Tms,
        Course::Register,
    ] {
        c.state.course = course;
        for command in 0..if course.is_battle() { 19 } else { 16 } {
            c.state.command = command;
            assert!(!c.wants_text_printer(B));
            assert!(!c.wants_text_printer(A | B));
            assert_eq!(
                c.wants_text_printer(A),
                matches!(command, 3 | 4 | 6) || command == if course.is_battle() { 13 } else { 10 }
            );
        }
    }
}

#[test]
fn source_intro_and_outro_symbols_cover_every_course() {
    for n in 0..6 {
        let course = Course::from_u8(n).unwrap();
        assert!(course.intro().ends_with("Script1"));
        assert!(course.outro().ends_with("Script2"));
    }
    assert_eq!(Course::from_u8(6), None);
}
