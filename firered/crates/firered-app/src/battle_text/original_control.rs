// Child of the integrated battle_text module; expectations are frozen original C.
// The expected stream is independent verbatim original C, frozen separately.
use super::*;
use serde_json::Value;
use std::collections::BTreeSet;
const ORIGINAL: &str = include_str!("../../../../../assets/recreation-navel-rock/drafts/battle-printer-original-next-001/attempt-004/run-1.jsonl");
const CASES: &str = include_str!("../../../../../assets/recreation-navel-rock/drafts/battle-printer-original-next-001/attempt-004/cases.jsonl");
fn n(v: &Value, key: &str) -> u64 {
    v[key].as_u64().unwrap()
}
fn flag(v: &Value, key: &str) -> bool {
    n(v, key) != 0
}
fn original_audio(events: &str) -> Vec<Sound> {
    events
        .split(';')
        .filter_map(|event| {
            if let Some(id) = event.strip_prefix("SE(").and_then(|s| s.strip_suffix(')')) {
                Some(Sound::Se(id.parse().unwrap()))
            } else if let Some(id) = event.strip_prefix("BGM(").and_then(|s| s.strip_suffix(')')) {
                Some(Sound::Bgm(id.parse().unwrap()))
            } else if event == "StopMusic" {
                Some(Sound::PauseMusic)
            } else if event == "ResumeMusic" {
                Some(Sound::ResumeMusic)
            } else {
                None
            }
        })
        .collect()
}
#[test]
fn original_c_msg0_printer_controller_and_live_vblank_keep_every_observed_state() {
    let rows: Vec<Value> = ORIGINAL
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let mut compared_cases = BTreeSet::new();
    let mut compared_rows = 0usize;
    let mut callbacks = 0usize;
    let mut excluded = BTreeSet::new();
    for fixture in CASES
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
    {
        let case = n(&fixture, "case");
        if n(&fixture, "window") != 0 {
            excluded.insert(fixture["name"].as_str().unwrap().to_owned());
            continue;
        }
        let flags = n(&fixture, "flags");
        let policy = Policy {
            text_speed: n(&fixture, "option") as u8,
            link: flags & 2 != 0,
            pokedude: flags & 65536 != 0,
            quest_log_playback: n(&fixture, "ql") == 2,
        };
        let raw = fixture["raw"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| n.as_u64().unwrap() as u8)
            .collect();
        let mut actual = Message::from_raw(0, raw, policy);
        let mut director_done = false;
        for expected in rows.iter().filter(|r| n(r, "case") == case) {
            let phase = expected["phase"].as_str().unwrap();
            let input = InputState::from_explicit_channels(
                n(expected, "held") as u16,
                0,
                n(expected, "new") as u16,
            );
            let audio = match phase {
                "registration" => Vec::new(),
                "reuse_print_before_vblank" => actual.printer(&InputState::new(), false),
                "reuse_registration" => {
                    // Frozen C StartCase calls BattlePutTextOnWindow(kClear)
                    // in the SAME window before its three requests reach VB.
                    let mut next = Message::from_raw(0, vec![0xbb, 0xfb, 0xbc, 0xff], policy);
                    next.reuse_window(&actual);
                    actual = next;
                    Vec::new()
                }
                "initial_vblank" | "after_vblank" => {
                    actual.vblank();
                    Vec::new()
                }
                "after_cb1" => {
                    director_done = actual.complete();
                    actual.controller();
                    Vec::new()
                }
                "after_cb2" => {
                    callbacks += 1;
                    actual.printer(
                        &input,
                        n(expected, "frame") < n(&fixture, "sound_busy_until"),
                    )
                }
                _ => panic!("unhandled original phase {phase}"),
            };
            let snapshot = actual.projection();
            for (product, source) in [
                ("state", "state"),
                ("offset", "offset"),
                ("text_speed", "text_speed"),
                ("delay_counter", "delay"),
                ("scroll_distance", "scroll_distance"),
                ("auto_scroll_delay", "auto_delay"),
                ("arrow_delay", "arrow_delay"),
                ("arrow_y", "arrow_y"),
            ] {
                assert_eq!(
                    snapshot[product].as_u64(),
                    expected[source].as_u64(),
                    "case{case} {phase} f{} {product}",
                    n(expected, "frame")
                );
            }
            for (product, source) in [
                ("active", "active"),
                ("controller_pending", "controller_pending"),
                ("sped_up", "sped"),
                ("auto_scroll", "auto_scroll"),
                ("alternate_arrow", "alternate_arrow"),
                ("can_ab", "can_ab"),
            ] {
                assert_eq!(
                    snapshot[product].as_bool(),
                    Some(flag(expected, source)),
                    "case{case} {phase} {product}"
                );
            }
            assert_eq!(snapshot["pen"], expected["pen"], "case{case} {phase}");
            assert_eq!(snapshot["origin"], expected["origin"], "case{case} {phase}");
            assert_eq!(snapshot["colors"], expected["colors"], "case{case} {phase}");
            assert_eq!(
                snapshot["queued"].as_bool(),
                Some(n(expected, "pending_dma") != 0),
                "coalesced pending request case{case} {phase}"
            );
            assert_eq!(
                director_done,
                flag(expected, "director_sees_done"),
                "case{case} {phase}"
            );
            let (cpu, visible) = actual.printer.battle_window_hashes();
            assert_eq!(
                u64::from(cpu),
                n(expected, "cpu_pixels_fnv"),
                "current CPU window case{case} {phase}"
            );
            assert_eq!(
                u64::from(visible),
                n(expected, "visible_pixels_fnv"),
                "actual VB publication case{case} {phase}"
            );
            if phase == "after_cb2" {
                assert_eq!(
                    audio,
                    original_audio(expected["events"].as_str().unwrap()),
                    "case{case} audio"
                );
            }
            assert!(
                snapshot["error"].is_null(),
                "candidate cannot skip unsupported source bytes"
            );
            compared_rows += 1;
        }
        compared_cases.insert(case);
    }
    assert_eq!(compared_cases.len(), 28);
    assert_eq!(compared_rows, 6529);
    assert_eq!(callbacks, 2157);
    assert_eq!(
        excluded.len(),
        5,
        "Oak24's Male font/window is explicitly not this MSG0 adapter"
    );
}
