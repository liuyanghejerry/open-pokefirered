// Frozen complete-original-C command differential; fixture provenance is beside the trace.
// This is the native RunTextPrinters declared-command boundary only. Actual
// Legacy/Native Game ScriptContext and Task80 behavior needs matrix layer B.
use super::{MailMessage, Sound};
use dotzuki_renderer::input::InputState;
use serde_json::Value;

fn n(row: &Value, key: &str) -> u64 {
    row.get(key)
        .unwrap_or_else(|| panic!("missing original-C field {key}"))
        .as_u64()
        .unwrap_or_else(|| panic!("noninteger original-C field {key}"))
}

fn assert_phase(p: &MailMessage, row: &Value, prefix: &str, name: &str) {
    let observed = p.battle_projection();
    let pairs = [
        ("state", "state"),
        ("offset", "offset"),
        ("delay", "delay_counter"),
    ];
    for (golden, actual) in pairs {
        assert_eq!(
            observed[actual]
                .as_u64()
                .expect("actual numeric printer field"),
            n(row, &format!("{prefix}{golden}")),
            "{name} frame{} {prefix}{golden}",
            n(row, "frame")
        );
    }
    assert_eq!(
        u64::from(p.active()),
        n(row, &format!("{prefix}active")),
        "{name} frame{} {prefix}active",
        n(row, "frame")
    );
}

#[test]
fn field_printer_complete_terminal_eos_callbacks_match_original_c496() {
    let inputs: Vec<Value> = serde_json::from_str(include_str!(
        "../../../assets/field_message_native/terminal-eos-native/inputs.json"
    ))
    .expect("declared original-C driver inputs");
    let rows: Vec<Value> =
        include_str!("../../../assets/field_message_native/terminal-eos-native/trace.jsonl")
            .lines()
            .map(|line| serde_json::from_str(line).expect("frozen original-C row"))
            .collect();
    assert_eq!(inputs.len(), 10);
    assert_eq!(rows.len(), 496);
    let mut consumed = 0;
    for fixture in &inputs {
        let name = fixture["case"].as_str().expect("case");
        let raw: Vec<u8> = fixture["raw"]
            .as_array()
            .expect("raw bytes")
            .iter()
            .map(|byte| u8::try_from(byte.as_u64().expect("byte")).expect("u8"))
            .collect();
        let mut p = MailMessage::field_register(raw, 2, 2, 2, None)
            .expect("declared ready native field printer");
        // Fixture only: original C admits TextPrinter.textSpeed directly before
        // its first callback. Public saved options do not expose raw speed1.
        p.speed = n(fixture, "native_text_speed") as u8;
        p.field_auto_scroll(
            fixture["auto_scroll"].as_bool().expect("auto flag"),
            fixture["quest_log_playback"].as_bool().expect("QL flag"),
        );
        let case_rows: Vec<_> = rows.iter().filter(|r| r["case"] == name).collect();
        assert_eq!(case_rows.len() as u64, n(fixture, "rows"));
        let mut sound_count = 0u64;
        for (index, row) in case_rows.iter().enumerate() {
            let frame = index as u64 + 1;
            assert_eq!(n(row, "frame"), frame, "{name} sequential C callbacks");
            assert_phase(&p, row, "before_", name);
            let before = p.battle_projection();
            let active_before = p.active();
            if active_before {
                // The original host supplies JOY_NEW independently of held;
                // replicate those admitted channels, not a new game input loop.
                let key = u16::from(frame == n(fixture, "fresh_A_frame"));
                let input = InputState::from_explicit_channels(0, 0, key);
                let done = p.run(&input, false).expect("actual native raw executor");
                assert_eq!(
                    done,
                    n(row, "active") == 0,
                    "{name} frame{frame} actual EOS return"
                );
            } else {
                // Original Task80 has already destroyed itself, so its later
                // ScriptContext-only callbacks must not advance the printer.
                assert_eq!(n(row, "last_render"), 65535);
                assert_eq!(p.battle_projection(), before);
            }
            for sound in p.take_sounds() {
                assert_eq!(sound, Sound::Se(5), "{name} frame{frame} original wait SE");
                sound_count += 1;
            }
            assert_phase(&p, row, "", name);
            let after = p.battle_projection();
            assert_eq!(
                after["auto_scroll_delay"].as_u64().expect("auto delay"),
                n(row, "auto_delay"),
                "{name} frame{frame} auto wait count"
            );
            assert_eq!(
                sound_count,
                n(row, "sounds"),
                "{name} frame{frame} sound count"
            );
            assert_eq!(
                p.painted.iter().filter(|byte| **byte == 187).count() as u64,
                n(row, "glyphs"),
                "{name} frame{frame} original A glyph count"
            );
            assert_eq!(after["arrow_delay"], 0);
            assert_eq!(after["arrow_y"], 0);
            assert_eq!(n(row, "arrows"), 0);
            consumed += 1;
        }
        assert!(!p.active(), "{name} must reach actual raw EOS");
    }
    assert_eq!(consumed, 496);
}
