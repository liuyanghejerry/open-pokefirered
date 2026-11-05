use super::*;

fn hash(h: u64, byte: u8) -> u64 {
    (h ^ u64::from(byte)).wrapping_mul(1099511628211)
}

#[test]
fn type_changes_match_all_25600_original_c_cases() {
    // verify_castform_original.py compiles CastformDataTypeChange verbatim
    // from 037335f4c725d7c9aecdac87066f2002b4bd7e14. Includes dual types,
    // overlapping weather bits, suppression and an ineligible species.
    let mut fingerprint = 14695981039346656037;
    for eligible in [false, true] {
        for has_effect in [false, true] {
            for weather in 0..256 {
                for a in [0, 10, 11, 15, 1] {
                    for b in [0, 10, 11, 15, 1] {
                        let change = data_change(eligible, [a, b], weather, has_effect);
                        let types = change.map_or([a, b], |f| [f.type_id(); 2]);
                        for byte in [change.map_or(0, |f| f as u8 + 1), types[0], types[1]] {
                            fingerprint = hash(fingerprint, byte);
                        }
                    }
                }
            }
        }
    }
    assert_eq!(fingerprint, 0x19e5eea51e45ab95);
}

#[test]
fn every_form_front_back_and_palette_matches_original_pngs() {
    let expected = [
        0x9c9b4a81de0fe020,
        0xd85ab22e5ebe5399,
        0x8eab60c6f7d2d19e,
        0x49d11b2984b6d539,
        0x67eae662b4f50826,
        0x67eae662b4f50826,
        0x1368efd6a5772b69,
        0x1368efd6a5772b69,
        0x33dc8e5edb1fb082,
        0x33dc8e5edb1fb082,
        0x5069e2b78f50df62,
        0x5069e2b78f50df62,
        0x3b10897ebecc3498,
        0x3b10897ebecc3498,
        0x1dc2176c5c6c15f3,
        0x1dc2176c5c6c15f3,
    ];
    for (f, form) in [Form::Normal, Form::Sun, Form::Rain, Form::Hail]
        .into_iter()
        .enumerate()
    {
        for back in [false, true] {
            for shiny in [false, true] {
                let art = pixels(form, back, shiny);
                assert_eq!(
                    art.iter().fold(14695981039346656037, |h, &b| hash(h, b)),
                    expected[f * 4 + usize::from(back) * 2 + usize::from(shiny)]
                );
                assert!(art.chunks_exact(4).any(|p| p[3] == 255));
            }
        }
    }
    assert_eq!(
        crate::IconDb::shared().front("CASTFORM"),
        Some(pixels(Form::Normal, false, false))
    );
    assert_eq!(
        crate::IconDb::shared().back("CASTFORM"),
        Some(pixels(Form::Normal, true, false))
    );
}
