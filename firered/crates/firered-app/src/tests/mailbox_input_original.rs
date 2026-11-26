use crate::mailbox::*;

#[test]
fn mailbox_input_all_9216_native_menu_list_rows_match_original_c() {
    let output = include_str!("../../../../../assets/recreation-mailbox/oracle/mailbox-input-original-002/run-1.csv");
    let mut rows = 0;
    for line in output.lines().skip(1) {
        let r: Vec<i32> = line.split(',').map(|v| v.parse().unwrap()).collect();
        assert_eq!(r.len(), 16);
        rows += 1;
        if r[0] == 0 {
            let mut pos = ListPosition {
                scroll: r[2] as u16,
                row: r[3] as u16,
            };
            let answer = list_input(r[1] as u8, &mut pos, r[4] as u16, r[5] as u16);
            assert_eq!(
                (answer.result, pos.scroll, pos.row, u8::from(answer.changed)),
                (r[6], r[7] as u16, r[8] as u16, r[9] as u8),
                "original row{rows}: {line}"
            );
            // Actual original selection changed callback produces one sound
            // iff the list moved; pixel service counts remain C-only scope.
            assert_eq!(r[9], i32::from(answer.changed));
        } else {
            let kind = match r[0] {
                1 => MenuKind::Top,
                2 => MenuKind::Submenu,
                3 => MenuKind::YesNo,
                _ => unreachable!(),
            };
            let mut cursor = r[3] as u8;
            let answer = menu_input(kind, &mut cursor, r[1] as u8, r[4] as u16, r[5] as u16);
            assert_eq!(
                (answer.result, cursor, answer.sounds),
                (r[6] as i8, r[8] as u8, r[9] as u8),
                "original row{rows}: {line}"
            );
            assert_eq!(
                r[15],
                i32::from(kind == MenuKind::YesNo && answer.result != -2)
            );
        }
    }
    assert_eq!(rows, 9216);
}
