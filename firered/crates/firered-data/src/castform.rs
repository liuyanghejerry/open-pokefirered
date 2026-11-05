//! CastformDataTypeChange and the original four picture/palette banks.
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Form {
    #[default]
    Normal,
    Sun,
    Rain,
    Hail,
}

impl Form {
    pub fn type_id(self) -> u8 {
        match self {
            Self::Normal => 0,
            Self::Sun => 10,
            Self::Rain => 11,
            Self::Hail => 15,
        }
    }
    pub fn front_y(self) -> i32 {
        [17, 9, 9, 8][self as usize]
    }
    pub fn elevation(self) -> i32 {
        [13, 14, 13, 13][self as usize]
    }
}

/// Original weather masks and independent `if` branches. With malformed
/// overlapping weather, later rain/hail tests observe earlier type writes.
/// Eligibility means live SPECIES_CASTFORM with ABILITY_FORECAST, not merely
/// a Castform picture copied through Transform.
pub fn data_change(
    eligible: bool,
    mut types: [u8; 2],
    weather: u16,
    has_effect: bool,
) -> Option<Form> {
    if !eligible {
        return None;
    }
    if !has_effect {
        return (!types.contains(&0)).then_some(Form::Normal);
    }
    let mut changed = None;
    for (applies, form) in [
        (weather & (7 | 0x60 | 0x80) == 0, Form::Normal),
        (weather & 0x60 != 0, Form::Sun),
        (weather & 7 != 0, Form::Rain),
        (weather & 0x80 != 0, Form::Hail),
    ] {
        if applies && !types.contains(&form.type_id()) {
            types = [form.type_id(); 2];
            changed = Some(form);
        }
    }
    changed
}

const PICTURES: &[u8; 16384] = include_bytes!("../../../assets/castform/pictures.4bpp");
const PALETTES: &[u8; 256] = include_bytes!("../../../assets/castform/palettes.u16le");

pub fn pixels(form: Form, back: bool, shiny: bool) -> &'static [u8] {
    static CACHE: OnceLock<[Vec<u8>; 16]> = OnceLock::new();
    let bank = form as usize * 4 + usize::from(back) * 2 + usize::from(shiny);
    &CACHE.get_or_init(|| {
        std::array::from_fn(|bank| {
            let form = bank / 4;
            let tile = (form * 2 + (bank % 4) / 2) * 2048;
            let palette = (form * 2 + bank % 2) * 32;
            let mut pixels = vec![0; 64 * 64 * 4];
            for y in 0..64 {
                for x in 0..64 {
                    let byte = PICTURES[tile + (y / 8 * 8 + x / 8) * 32 + y % 8 * 4 + x % 8 / 2];
                    let index = usize::from((byte >> ((x & 1) * 4)) & 15);
                    let at = palette + index * 2;
                    let word = u16::from_le_bytes([PALETTES[at], PALETTES[at + 1]]);
                    let expand = |v: u16| ((v << 3) | (v >> 2)) as u8;
                    pixels[(y * 64 + x) * 4..(y * 64 + x + 1) * 4].copy_from_slice(&[
                        expand(word & 31),
                        expand((word >> 5) & 31),
                        expand((word >> 10) & 31),
                        if index == 0 { 0 } else { 255 },
                    ]);
                }
            }
            pixels
        })
    })[bank]
}

#[cfg(test)]
mod tests;
