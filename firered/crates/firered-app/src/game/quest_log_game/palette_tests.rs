//! Native RGB555 differential only. Field bank selection, weather scheduling,
//! object layers and actual displayed VBlank phase are separately reviewed.
use super::*;
use dotzuki_engine::render_config::RenderConfig;

fn source_word(bytes: &[u8], index: usize) -> u16 {
    u16::from_le_bytes([bytes[index * 2], bytes[index * 2 + 1]])
}
fn expanded(raw: u16) -> [u8; 4] {
    let c = |v: u16| ((v << 3) | (v >> 2)) as u8;
    [c(raw & 31), c((raw >> 5) & 31), c((raw >> 10) & 31), 255]
}

#[test]
fn quest_log_world_all_native_colors_and_seventeen_tones_match_original_c() {
    let original = include_bytes!("../../../../../../assets/recreation-quest-log-playback/oracle/palette-001/inverted-a.bin");
    let grayscale = include_bytes!("../../../../../../assets/recreation-quest-log-playback/oracle/palette-001/gray-a.bin");
    assert_eq!(original.len(), 17 * 32768 * 2);
    assert_eq!(grayscale.len(), 32768 * 2);
    let mut game = FireRedGame::new("PalletTown").unwrap();
    game.quest_log_playback = QuestLogPlayback::new([1, 0, 0, 0]).map(Box::new);
    game.quest_log_field.tint = 1;
    let mut source = FrameBuffer::new(RenderConfig::new(32768, 1), Rgba::BLACK);
    for raw in 0..32768u16 {
        source.data[usize::from(raw) * 4..usize::from(raw) * 4 + 4].copy_from_slice(&expanded(raw));
    }
    for tone in 0..=16u8 {
        game.quest_log_field.tone = tone;
        let mut frame = source.clone();
        game.quest_log_tint_world(&mut frame);
        let mut count = 0;
        let mut first = None;
        for raw in 0..32768usize {
            let expected = source_word(original, usize::from(tone) * 32768 + raw);
            if tone == 16 {
                assert_eq!(
                    expected,
                    source_word(grayscale, raw),
                    "original-C grayscale versus tone16 at {raw:04x}"
                );
            }
            let rgba = expanded(expected);
            if frame.data[raw * 4..raw * 4 + 4] != rgba {
                count += 1;
                if first.is_none() {
                    first = Some((raw, frame.data[raw * 4..raw * 4 + 4].to_vec(), rgba));
                }
            }
        }
        assert_eq!(count, 0, "tone {tone}, first {first:?}");
    }
}

#[test]
fn quest_log_world_tint_requires_both_owner_and_tint_mode() {
    let mut game = FireRedGame::new("PalletTown").unwrap();
    let original = FrameBuffer::new(RenderConfig::new(1, 1), Rgba::new(253, 177, 91, 43));
    game.quest_log_field.tint = 1;
    game.quest_log_field.tone = 16;
    let mut no_owner = original.clone();
    game.quest_log_tint_world(&mut no_owner);
    assert_eq!(no_owner.data, original.data);
    game.quest_log_playback = QuestLogPlayback::new([1, 0, 0, 0]).map(Box::new);
    game.quest_log_field.tint = 0;
    let mut no_tint = original.clone();
    game.quest_log_tint_world(&mut no_tint);
    assert_eq!(no_tint.data, original.data);
}
