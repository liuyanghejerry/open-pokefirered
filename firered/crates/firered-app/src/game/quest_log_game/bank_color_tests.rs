//! Original quest_log.c:1244/1267 palette ranges. The RGB555 transform itself
//! is independently compiled from palette.c in oracle/palette-001. This tests
//! the production indexed palette adapter, not the cfg(test) whole-frame helper.
use super::*;

fn rgb555(raw: u16) -> Rgba {
    let channel = |shift: u32| {
        let q = ((raw >> shift) & 31) as u8;
        (q << 3) | (q >> 2)
    };
    Rgba::new(channel(0), channel(5), channel(10), 173)
}
fn original_inverted(raw: u16, tone: u8) -> u16 {
    let bytes = include_bytes!("../../../../../../assets/recreation-quest-log-playback/oracle/palette-001/inverted-a.bin");
    let offset = (usize::from(tone) * 32768 + usize::from(raw)) * 2;
    u16::from_le_bytes([bytes[offset], bytes[offset + 1]])
}
fn original_black_three(raw: u16) -> u16 {
    // SlightlyDarkenPalsInWeather -> BlendPalettesAt(..., RGB_BLACK, 3).
    // Native BlendPalette interpolates each signed five-bit component.
    let c = |shift: u32| {
        let q = i32::from((raw >> shift) & 31);
        ((q + ((-q * 3) >> 4)) as u16) << shift
    };
    c(0) | c(5) | c(10)
}
fn game_with_owner() -> FireRedGame {
    let mut game = FireRedGame::new("PalletTown").unwrap();
    game.quest_log_playback = QuestLogPlayback::new([1, 0, 0, 0]).map(Box::new);
    game.quest_log_field.tint = 1;
    game.quest_log_field.tone = 16;
    game
}

#[test]
fn quest_log_indexed_restore_ranges_preserve_bg_zero_and_interface_banks() {
    let mut game = game_with_owner();
    // Source CopyPaletteInvertedTint calls cover BG[1, 224) and OBJ[256, 512).
    // Equal input colours must diverge solely by their physical palette index.
    let cases = [(0, false), (1, true), (223, true), (224, false),
                 (239, false), (240, false), (255, false), (256, true), (511, true)];
    for tone in 0..=16 {
        game.quest_log_field.tone = tone;
        for raw in [0, 1, 31, 31 << 5, 31 << 10, 0x294a, 0x53d7, 0x7fff] {
            for (index, transformed) in cases {
                let expected = if transformed { original_inverted(raw, tone) } else { raw };
                assert_eq!(game.quest_log_palette_color(rgb555(raw), index), rgb555(expected),
                    "palette index {index}, RGB555 {raw:04x}, tone {tone}");
            }
        }
    }
}

#[test]
fn quest_log_final_weather_darken_uses_exact_source_bank_ranges_before_tint() {
    let mut game = game_with_owner();
    game.quest_log_field.weather_darken = true;
    // QL_SlightlyDarkenSomePals' five actual calls: BG0..12, OBJ1,
    // OBJ6..9, OBJ11..15. Weather IDs come from constants/weather.h.
    let mut affected = [false; 512];
    for (start, length) in [(0, 13 * 16), (256 + 16, 16),
                             (256 + 6 * 16, 4 * 16), (256 + 11 * 16, 5 * 16)] {
        affected[start..start + length].fill(true);
    }
    for weather in 0..=20 {
        game.field_weather = weather;
        let dark_weather = [3, 4, 5, 11, 13].contains(&weather);
        for tone in [0, 7, 16] {
            game.quest_log_field.tone = tone;
            for raw in [0x001f, 0x03e0, 0x7c00, 0x53d7, 0x7fff] {
                for (index, dark_bank) in affected.iter().copied().enumerate() {
                    let darkened = if dark_weather && dark_bank { original_black_three(raw) } else { raw };
                    // RestoreScreen excludes index0 and interface BG14/15;
                    // their weather treatment is independently retained.
                    let expected = if (index > 0 && index < 224) || index >= 256 {
                        original_inverted(darkened, tone)
                    } else { darkened };
                    assert_eq!(game.quest_log_palette_color(rgb555(raw), index), rgb555(expected),
                        "weather {weather}, index {index}, RGB555 {raw:04x}, tone {tone}");
                }
            }
        }
    }
}

#[test]
fn quest_log_indexed_palette_and_independent_bg_obj_fade_require_owner() {
    let mut game = game_with_owner();
    let source = rgb555(0x53d7);
    game.quest_log_field.visible_fade = 3;
    game.quest_log_field.visible_obj_fade = 11;
    // The actual world compositor invokes field_palette_color after selecting
    // its winning BG/OBJ layer. The same source colour must use separate banks.
    assert_eq!(game.field_palette_color(source, false),
        crate::fade::blend_rgb(source, FadeColor::Black, 3));
    assert_eq!(game.field_palette_color(source, true),
        crate::fade::blend_rgb(source, FadeColor::Black, 11));
    assert_ne!(game.field_palette_color(source, false), game.field_palette_color(source, true));
    game.quest_log_playback = None;
    game.quest_log_field.weather_darken = true;
    game.field_weather = 11;
    for index in [0, 1, 223, 224, 240, 256, 511] {
        assert_eq!(game.quest_log_palette_color(source, index), source,
            "stale playback tint/weather cannot affect ordinary field index {index}");
    }
    assert_eq!(game.quest_log_fade_color(source, false), None);
    assert_eq!(game.quest_log_fade_color(source, true), None);
    assert_eq!(game.field_palette_color(source, false), source);
    assert_eq!(game.field_palette_color(source, true), source);
}
