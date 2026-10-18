//! The type-selection command in BPRE revision 0, including its rejection
//! draws and original fallback indexing. Callers own script PC and text.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LastLanded {
    None,
    Unavailable,
    Move { two_turn: bool },
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Input {
    pub last_landed: LastLanded,
    pub last_hit_by_type: u16,
    pub source_multiple_turns: bool,
    pub types: [u8; 2],
}

/// Original `IsTwoTurnsMove`: the current source battler's lock is a
/// separate check; an arbitrary multi-turn effect does not pass this test.
pub(crate) fn is_two_turn(effect: &str) -> bool {
    matches!(
        effect,
        "EFFECT_SKULL_BASH"
            | "EFFECT_RAZOR_WIND"
            | "EFFECT_SKY_ATTACK"
            | "EFFECT_SOLAR_BEAM"
            | "EFFECT_SEMI_INVULNERABLE"
            | "EFFECT_BIDE"
    )
}

// gTypeEffectiveness is 336 bytes at ROM 0x0824f050. The original `>`
// accepts index 112 as well as 0..111. These three following bytes are the
// actual BPRE0 ROM bytes (the start of the NORMAL type name), not a sentinel.
// Keep the command's sizeof bound at 336 when reproducing the address read.
const TABLE_BYTES: usize = 336;
const ROM_TABLE_AND_NEXT: [u8; TABLE_BYTES + 3] = [
    0, 5, 5, 0, 8, 5, 10, 10, 5, 10, 11, 5, 10, 12, 20, 10, 15, 20, 10, 6, 20, 10, 5, 5, 10, 16, 5,
    10, 8, 20, 11, 10, 20, 11, 11, 5, 11, 12, 5, 11, 4, 20, 11, 5, 20, 11, 16, 5, 13, 11, 20, 13,
    13, 5, 13, 12, 5, 13, 4, 0, 13, 2, 20, 13, 16, 5, 12, 10, 5, 12, 11, 20, 12, 12, 5, 12, 3, 5,
    12, 4, 20, 12, 2, 5, 12, 6, 5, 12, 5, 20, 12, 16, 5, 12, 8, 5, 15, 11, 5, 15, 12, 20, 15, 15,
    5, 15, 4, 20, 15, 2, 20, 15, 16, 20, 15, 8, 5, 15, 10, 5, 1, 0, 20, 1, 15, 20, 1, 3, 5, 1, 2,
    5, 1, 14, 5, 1, 6, 5, 1, 5, 20, 1, 17, 20, 1, 8, 20, 3, 12, 20, 3, 3, 5, 3, 4, 5, 3, 5, 5, 3,
    7, 5, 3, 8, 0, 4, 10, 20, 4, 13, 20, 4, 12, 5, 4, 3, 20, 4, 2, 0, 4, 6, 5, 4, 5, 20, 4, 8, 20,
    2, 13, 5, 2, 12, 20, 2, 1, 20, 2, 6, 20, 2, 5, 5, 2, 8, 5, 14, 1, 20, 14, 3, 20, 14, 14, 5, 14,
    17, 0, 14, 8, 5, 6, 10, 5, 6, 12, 20, 6, 1, 5, 6, 3, 5, 6, 2, 5, 6, 14, 20, 6, 7, 5, 6, 17, 20,
    6, 8, 5, 5, 10, 20, 5, 15, 20, 5, 1, 5, 5, 4, 5, 5, 2, 20, 5, 6, 20, 5, 8, 5, 7, 0, 0, 7, 14,
    20, 7, 17, 5, 7, 8, 5, 7, 7, 20, 16, 16, 20, 16, 8, 5, 17, 1, 5, 17, 14, 20, 17, 7, 20, 17, 17,
    5, 17, 8, 5, 8, 10, 5, 8, 11, 5, 8, 13, 5, 8, 15, 20, 8, 5, 20, 8, 8, 5, 254, 254, 0, 0, 7, 0,
    1, 7, 0, 255, 255, 0, 200, 201, 204,
];

/// `Cmd_settypetorandomresistance`, battle_script_commands.c:7699–7758.
/// `random` is the original 16-bit Random() result, before any reduction.
pub(crate) fn resolve(input: Input, mut random: impl FnMut() -> u16) -> Option<u8> {
    match input.last_landed {
        LastLanded::None | LastLanded::Unavailable => return None,
        LastLanded::Move { two_turn: true } if input.source_multiple_turns => return None,
        LastLanded::Move { .. } => {}
    }
    let table = &ROM_TABLE_AND_NEXT;
    let mut last_i = 0;
    for _ in 0..1000 {
        let row = loop {
            let i = usize::from(random() % 128);
            if i <= TABLE_BYTES / 3 {
                break i;
            }
        };
        last_i = row * 3;
        if u16::from(table[last_i]) == input.last_hit_by_type
            && table[last_i + 2] <= 5
            && !input.types.contains(&table[last_i + 1])
        {
            return Some(table[last_i + 1]);
        }
    }
    for j in (0..TABLE_BYTES).step_by(3) {
        if table[j] == 254 || table[j] == 255 {
            continue;
        }
        // Retail checks the last random entry's type (`i`), even while
        // scanning `j`. Using j here changes both success and failure cases.
        if u16::from(table[j]) == input.last_hit_by_type
            && table[j + 2] <= 5
            && !input.types.contains(&table[last_i + 1])
        {
            return Some(table[j + 1]);
        }
    }
    None
}

#[cfg(test)]
#[path = "conversion2_native_tests.rs"]
mod native_tests;
