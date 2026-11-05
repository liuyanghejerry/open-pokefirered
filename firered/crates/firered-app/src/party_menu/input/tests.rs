use super::*;

#[test]
fn double_layout_buttons_and_all_presence_states_match_original_c() {
    let news = [0, 1, 2, 3, 8, 9, 10, 11, 16, 32, 64, 128, 256, 512];
    let repeats = [
        0, 1, 2, 3, 8, 16, 32, 64, 128, 48, 192, 65, 129, 256, 512, 768, 528,
    ];
    let mut states = 0;
    for line in include_str!("../../../tests/fixtures/double_party_input/expected.csv").lines() {
        let r: Vec<u64> = line.split(',').map(|s| s.parse().unwrap()).collect();
        let (present, start, remembered) = (r[0] as u8, r[1] as u8, r[2] as u8);
        let mut hash = 14695981039346656037u64;
        for new in news {
            for repeated in repeats {
                for lr in 0..3 {
                    let mut nav = DoubleNavigation {
                        last_selected: remembered,
                    };
                    let mut slot = start;
                    let button = nav.buttons(&mut slot, present, new, repeated, lr);
                    let changed = slot != start;
                    let animation = if changed { [start, 0, slot, 1] } else { [0; 4] };
                    for byte in [
                        button as u8,
                        (button >> 8) as u8,
                        slot,
                        nav.last_selected,
                        if changed { 5 } else { 0 },
                        if changed { 2 } else { 0 },
                        animation[0],
                        animation[1],
                        animation[2],
                        animation[3],
                    ] {
                        hash = (hash ^ u64::from(byte)).wrapping_mul(1099511628211);
                    }
                }
            }
        }
        assert_eq!(hash, r[3], "presence/slot/memory state {line}");
        states += 1;
    }
    assert_eq!(states, 2688);
}

#[test]
fn returning_right_reuses_the_last_row_and_a_new_visit_forgets_it() {
    let mut nav = DoubleNavigation::default();
    for (from, left, right) in [(3, 0, 3), (5, 1, 5)] {
        let mut slot = from;
        nav.buttons(&mut slot, 63, 0x20, 0x20, 0);
        assert_eq!(slot, left);
        nav.buttons(&mut slot, 63, 0x10, 0x10, 0);
        assert_eq!(slot, right);
        nav.buttons(&mut slot, 63, 0x20, 0x20, 0);
        // Remembering an absent slot does not fall back to its adjacent row.
        nav.buttons(&mut slot, 63 ^ (1 << from), 0x10, 0x10, 0);
        assert_eq!(slot, left);
        nav = DoubleNavigation::default();
        nav.buttons(&mut slot, 63, 0x10, 0x10, 0);
        assert_eq!(slot, from - 1);
    }
}
