use super::*;

#[test]
fn summary_status_all_frames_match_original_summary_sheet_and_animation_order() {
    let original=include_bytes!("../tests/fixtures/summary_indicators_status_original_rgba.bin");
    assert_eq!(status_icon_sheet(),original);
    for ailment in 1..=7u8 {
        let start=usize::from(ailment-1)*32*8*4;
        assert_eq!(status_icon(ailment).unwrap(),&original[start..start+32*8*4]);
    }
    for ailment in 0..=255u8 {
        assert_eq!(status_icon(ailment).is_some(),(1..=7).contains(&ailment));
    }
}

#[test]
fn all_sixteen_marking_combos_use_summary_override_palette_and_safe_low_nibble() {
    let original=include_bytes!("../tests/fixtures/summary_indicators_markings_original_rgba.bin");
    assert_eq!(marking_sheet(),original);
    for markings in 0..=255u8 {
        let start=usize::from(markings&15)*32*8*4;
        assert_eq!(marking_combo(markings),&original[start..start+32*8*4]);
    }
    assert_ne!(marking_combo(1),marking_combo(2));
    assert_ne!(marking_combo(0),marking_combo(15));
}

#[test]
fn cured_pokerus_is_the_original_separate_obj_with_transparent_index_zero() {
    let original=include_bytes!("../tests/fixtures/summary_indicators_cured_original_rgba.bin");
    assert_eq!(pokerus_cured_icon(),original);
    assert!(original.chunks_exact(4).any(|pixel|pixel[3]==0));
    assert!(original.chunks_exact(4).any(|pixel|pixel==[0,0,0,255]));
    assert!(original.chunks_exact(4).all(|pixel|pixel==[0,0,0,0]||pixel==[0,0,0,255]));
}
