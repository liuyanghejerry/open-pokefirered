use super::*;
use crate::quest_log::{decode_script, Command};

#[derive(serde::Deserialize)]
struct Case {
    id: u16,
    repeat_index: u8,
    command: Vec<u8>,
    expected: Vec<u8>,
    #[serde(default)]
    badges: bool,
    #[serde(default)]
    dept: bool,
}

#[test]
fn quest_log_event_text_matches_all_original_c_loaders_and_branch_cases() {
    let cases: Vec<Case> =
        serde_json::from_str(include_str!("../../../../../assets/recreation-quest-log-playback/oracle/event-text-004/cases.json")).unwrap();
    assert_eq!(cases.len(), 392);
    let mut ids = std::collections::BTreeSet::new();
    let mut mismatches = Vec::new();
    for (i, case) in cases.into_iter().enumerate() {
        ids.insert(case.id);
        let command = decode_script(&case.command).commands.remove(0);
        let mut ctx = TextContext::from_names(
            "RED",
            "BLUE",
            &std::array::from_fn(|b| format!("BOX{}", b + 1)),
            [case.badges; 8],
        );
        ctx.celadon_department_store = case.dept;
        match format_event(&command, case.repeat_index, &ctx) {
            Ok(text) if text.bytes == case.expected => {}
            Ok(text) => {
                let at = text
                    .bytes
                    .iter()
                    .zip(&case.expected)
                    .position(|(a, b)| a != b)
                    .unwrap_or(text.bytes.len().min(case.expected.len()));
                mismatches.push(format!(
                    "case {i} id {} repeat {} at {at}, lengths {}/{}",
                    case.id,
                    case.repeat_index,
                    text.bytes.len(),
                    case.expected.len()
                ));
            }
            Err(e) => mismatches.push(format!("case {i} id {}: {e}", case.id)),
        }
    }
    assert_eq!(ids, (3..=42).filter(|id| !matches!(id, 39 | 41)).collect());
    assert!(
        mismatches.is_empty(),
        "{} original C mismatches: {}",
        mismatches.len(),
        mismatches.join("; ")
    );
}

#[test]
fn quest_log_event_native_names_controls_and_byte_length_are_preserved() {
    let mut ctx = TextContext::default();
    ctx.player_name = vec![0xfc, 0x15, 1, 2, 3, 0xfc, 0x16, EOS];
    ctx.rival_name = encode_name("BLUE");
    let cmd = Command::Event {
        header: 0x2021,
        action_index: 0,
        payloads: vec![vec![1, 0, 154, 1, 0, 0]],
    };
    let first = format_event(&cmd, 0, &ctx).unwrap();
    assert!(first.bytes.starts_with(trimmed(&ctx.player_name)));
    assert_eq!(
        first.encoded_len_without_newline(),
        first
            .bytes
            .iter()
            .filter(|&&c| c != NEWLINE && c != EOS)
            .count()
    );
    assert!(format_event(&cmd, 1, &ctx)
        .unwrap()
        .bytes
        .windows(4)
        .any(|w| w == trimmed(&ctx.rival_name)));
    assert_eq!(first.bytes.last(), Some(&EOS));
}

#[test]
fn quest_log_text_saved_location_and_header_keep_original_native_spacing() {
    let ctx = TextContext::from_names(
        "RED",
        "BLUE",
        &std::array::from_fn(|b| format!("BOX{}", b + 1)),
        [false; 8],
    );
    let saved = saved_game_at_location(c("MAPSEC_PALLET_TOWN"), &ctx).unwrap();
    assert_eq!(
        saved.bytes,
        encode_name("And RED saved the game at this\nlocation: PALLET TOWN.")
    );
    let header = previously_on_quest(0).unwrap();
    let mut scene4 = trimmed(&header.bytes).to_vec();
    scene4.extend(encode_name("4"));
    assert_eq!(previously_on_quest(4).unwrap().bytes, scene4);
    // In native strings FC controls are counted as bytes too; FE alone is
    // omitted, and EOS terminates. No Unicode character count is involved.
    assert_eq!(
        NativeText {
            bytes: vec![0xfc, 0x15, 1, NEWLINE, 0xfc, 0x16, EOS, 5]
        }
        .encoded_len_without_newline(),
        5
    );
}

#[test]
fn quest_log_text_invalid_commands_fail_without_inventing_recap() {
    let ctx = TextContext::default();
    assert_eq!(
        format_event(
            &Command::Action {
                header: 39,
                duration: 0,
                data: [0; 4]
            },
            0,
            &ctx
        ),
        Err(FormatError::NotEvent)
    );
    assert_eq!(
        format_event(
            &Command::Event {
                header: 3,
                action_index: 0,
                payloads: vec![vec![1, 0]]
            },
            0,
            &ctx
        ),
        Err(FormatError::MalformedEvent)
    );
    assert_eq!(
        format_event(
            &Command::Event {
                header: 3,
                action_index: 0,
                payloads: vec![vec![1, 0, 2, 0]]
            },
            1,
            &ctx
        ),
        Err(FormatError::InvalidRepeat(1))
    );
}
