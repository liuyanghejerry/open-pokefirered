use super::*;

fn tokens(effects: &[Effect]) -> String {
    use std::fmt::Write;
    let mut out = String::new();
    for effect in effects {
        match *effect {
            Effect::Pocket(n) => write!(out, "P{n}|").unwrap(),
            Effect::Cursor(n) => write!(out, "C{n}|").unwrap(),
            Effect::Context { item, menu } => write!(out, "X{item}:{}|", menu as u8).unwrap(),
            Effect::ContextCursor(n) => write!(out, "M{n}|").unwrap(),
            Effect::Register(n) => write!(out, "R{n}|").unwrap(),
            Effect::RebuildBag => out.push_str("B|"),
            Effect::ClearContext => out.push_str("H|"),
            Effect::CloseBagWindow => out.push_str("CW|"),
            Effect::RestoreBag => out.push_str("RB|"),
            Effect::RestoreTm => out.push_str("RT|"),
            Effect::Fade {
                mask,
                delay,
                start,
                end,
            } => write!(out, "F{mask}:{delay}:{start}:{end}|").unwrap(),
            Effect::ShadeDescription(n) => write!(out, "S{}|", u8::from(n)).unwrap(),
            Effect::Text(s) => write!(out, "T{s}|").unwrap(),
            Effect::RunTextPrinters => out.push_str("TP|"),
            Effect::ClearText => out.push_str("CT|"),
            Effect::PartyRight => out.push_str("PR|"),
            Effect::PartySelection => out.push_str("PS|"),
            Effect::PartyMedicine => out.push_str("PM|"),
            Effect::PartySendOut => out.push_str("PO|"),
            Effect::PlaySe(n) => write!(out, "SE{n}|").unwrap(),
            Effect::Finish { outcome, cancelled } => {
                write!(out, "E{}:{}|", outcome as u8, u8::from(cancelled)).unwrap()
            }
        }
    }
    out
}

#[test]
fn original_c_automatic_bag_tm_party_117_cases_and_48082_callbacks() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../assets/recreation-teachy-tv/oracle/demo-host-001/trace-a.csv");
    let csv = std::fs::read_to_string(path).unwrap();
    let mut demo = Demo::new(Kind::RegisterBag);
    let mut cases = 0;
    let mut rows = 0;
    let mut se_count = 0;
    for line in csv.lines().skip(1) {
        let cols: Vec<&str> = line.split(',').collect();
        assert_eq!(cols.len(), 16, "trace schema {line}");
        let c: Vec<u32> = cols[..15].iter().map(|s| s.parse().unwrap()).collect();
        let effects = if c[2] == 0 {
            demo = Demo::new(
                [
                    Kind::RegisterBag,
                    Kind::TmsBag,
                    Kind::StatusBag,
                    Kind::CatchingBag,
                    Kind::TmCase,
                    Kind::StatusParty,
                    Kind::MatchupsParty,
                ][c[3] as usize],
            );
            cases += 1;
            se_count = 0;
            vec![]
        } else {
            let input = Inputs {
                new_keys: c[4] as u16,
                fade_active: c[5] != 0,
                services_busy: c[6] != 0,
                text_active: c[7] != 0,
                window_busy: c[8] != 0,
                leaf_complete: c[9] != 0,
            };
            let wants = demo.wants_text_printer(input.new_keys);
            let effects = demo.callback(input);
            assert_eq!(
                wants,
                effects.contains(&Effect::RunTextPrinters),
                "printer leaf case{} step{}",
                c[0],
                c[1]
            );
            effects
        };
        se_count += effects
            .iter()
            .filter(|e| matches!(e, Effect::PlaySe(_)))
            .count() as u32;
        assert_eq!(
            [
                demo.task as u32,
                u32::from(demo.timer),
                u32::from(demo.state),
                u32::from(demo.cancelled),
                se_count
            ],
            c[10..15],
            "original C task/state case{} step{}",
            c[0],
            c[1]
        );
        assert_eq!(
            tokens(&effects),
            cols[15],
            "original C ordered leaf calls case{} step{}",
            c[0],
            c[1]
        );
        rows += 1;
    }
    assert_eq!((cases, rows), (117, 48082));
}
