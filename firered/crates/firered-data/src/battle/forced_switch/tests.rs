use super::*;

fn check(row: &[u32], single: bool) {
    let (seed, target, alive, eggs, empty, attacker, defender) =
        (row[0], row[1], row[2], row[3], row[4], row[5], row[6]);
    let (trainer, active, result) = if single {
        (row[7] != 0, vec![row[8] as u8], &row[9..])
    } else {
        (true, vec![0, 1], &row[7..])
    };
    let usable = std::array::from_fn(|i| {
        alive & (1 << i) != 0 && eggs & (1 << i) == 0 && empty & (1 << i) == 0
    });
    let mut state = seed;
    let mut calls = 0;
    let outcome = select(
        attacker as u8,
        defender as u8,
        trainer.then_some(Party {
            usable: &usable,
            active: &active,
        }),
        || {
            state = state.wrapping_mul(0x41c64e6d).wrapping_add(0x6073);
            calls += 1;
            (state >> 16) as u16
        },
    );
    let expected = if result[0] == 0 {
        Outcome::Failed
    } else if trainer {
        Outcome::Party(result[1] as u8)
    } else {
        Outcome::Wild
    };
    assert_eq!(
        (outcome, state, calls),
        (expected, result[2], result[3]),
        "target={target}, row={row:?}"
    );
}

#[test]
fn non_link_force_switch_matches_original_c_single_wild_and_double() {
    for (csv, single, expected) in [
        (
            include_str!("../../../../../assets/forced_switch_native/single.csv"),
            true,
            3456,
        ),
        (
            include_str!("../../../../../assets/forced_switch_native/trace.csv"),
            false,
            1152,
        ),
    ] {
        let mut rows = 0;
        for row in csv.lines().skip(1) {
            check(
                &row.split(',')
                    .map(|n| n.parse().unwrap())
                    .collect::<Vec<_>>(),
                single,
            );
            rows += 1;
        }
        assert_eq!(rows, expected);
    }
}
