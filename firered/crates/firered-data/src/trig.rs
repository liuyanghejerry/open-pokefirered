//! The ROM's own trigonometry (`src/trig.c`): `gSineTable` and the two
//! scalers every wave-like effect in this crate and the app builds on
//! (`Sin`/`Cos`, :505-530).

/// `gSineTable` (src/trig.c): Q8.8 sin values for `Sin(index, amplitude)`.
/// The table itself, for the callers that index it directly.
pub fn sine_table() -> &'static [i16; 256] {
    &SINE_TABLE
}

const SINE_TABLE: [i16; 256] = [
       0,    6,   12,   18,   25,   31,   37,   43,
      49,   56,   62,   68,   74,   80,   86,   92,
      97,  103,  109,  115,  120,  126,  131,  136,
     142,  147,  152,  157,  162,  167,  171,  176,
     181,  185,  189,  193,  197,  201,  205,  209,
     212,  216,  219,  222,  225,  228,  231,  234,
     236,  238,  241,  243,  244,  246,  248,  249,
     251,  252,  253,  254,  254,  255,  255,  255,
     256,  255,  255,  255,  254,  254,  253,  252,
     251,  249,  248,  246,  244,  243,  241,  238,
     236,  234,  231,  228,  225,  222,  219,  216,
     212,  209,  205,  201,  197,  193,  189,  185,
     181,  176,  171,  167,  162,  157,  152,  147,
     142,  136,  131,  126,  120,  115,  109,  103,
      97,   92,   86,   80,   74,   68,   62,   56,
      49,   43,   37,   31,   25,   18,   12,    6,
       0,   -6,  -12,  -18,  -25,  -31,  -37,  -43,
     -49,  -56,  -62,  -68,  -74,  -80,  -86,  -92,
     -97, -103, -109, -115, -120, -126, -131, -136,
    -142, -147, -152, -157, -162, -167, -171, -176,
    -181, -185, -189, -193, -197, -201, -205, -209,
    -212, -216, -219, -222, -225, -228, -231, -234,
    -236, -238, -241, -243, -244, -246, -248, -249,
    -251, -252, -253, -254, -254, -255, -255, -255,
    -256, -255, -255, -255, -254, -254, -253, -252,
    -251, -249, -248, -246, -244, -243, -241, -238,
    -236, -234, -231, -228, -225, -222, -219, -216,
    -212, -209, -205, -201, -197, -193, -189, -185,
    -181, -176, -171, -167, -162, -157, -152, -147,
    -142, -136, -131, -126, -120, -115, -109, -103,
     -97,  -92,  -86,  -80,  -74,  -68,  -62,  -56,
     -49,  -43,  -37,  -31,  -25,  -18,  -12,   -6,
];

/// The ROM's `Sin(index, amplitude)` (trig.c:514): `amplitude * sin(index*pi/128)`
/// in Q8.8, shifted back down.
pub fn sin_scaled(index: u8, amplitude: i32) -> i32 {
    (SINE_TABLE[index as usize] as i32 * amplitude) >> 8
}

/// The ROM's `Cos(index, amplitude)` (trig.c:528): the sine a quarter turn on.
pub fn cos_scaled(index: u8, amplitude: i32) -> i32 {
    sin_scaled(index.wrapping_add(64), amplitude)
}

#[inline]
fn bios_arctan_q14(x: i32) -> i32 {
    let a = -((x * x) >> 14);
    let mut r = ((0xA9 * a) >> 14) + 0x390;
    r = ((r * a) >> 14) + 0x91C;
    r = ((r * a) >> 14) + 0xFB6;
    r = ((r * a) >> 14) + 0x16AA;
    r = ((r * a) >> 14) + 0x2081;
    r = ((r * a) >> 14) + 0x3651;
    r = ((r * a) >> 14) + 0xA2F9;
    (x * r) >> 16
}

/// GBA BIOS `SWI 0x0A` `ArcTan2(x, y)` in `1/65536` full-circle turns (`0..=0xFFFF`).
/// Pure 32-bit integer polynomial (zero `f32`/`f64`), matching hardware `ArcTan2`.
pub fn gba_bios_arctan2(x: i32, y: i32) -> u16 {
    if y == 0 {
        return if x >= 0 { 0 } else { 0x8000 };
    }
    if x == 0 {
        return if y >= 0 { 0x4000 } else { 0xC000 };
    }
    if y >= 0 {
        if x >= 0 {
            if x >= y {
                bios_arctan_q14((y << 14) / x) as u16
            } else {
                0x4000u16.wrapping_sub(bios_arctan_q14((x << 14) / y) as u16)
            }
        } else if -x >= y {
            0x8000u16.wrapping_sub(bios_arctan_q14((y << 14) / (-x)) as u16)
        } else {
            0x4000u16.wrapping_add(bios_arctan_q14(((-x) << 14) / y) as u16)
        }
    } else if x < 0 {
        if -x > -y {
            0x8000u16.wrapping_add(bios_arctan_q14(((-y) << 14) / (-x)) as u16)
        } else {
            0xC000u16.wrapping_sub(bios_arctan_q14(((-x) << 14) / (-y)) as u16)
        }
    } else if x >= -y {
        0u16.wrapping_sub(bios_arctan_q14(((-y) << 14) / x) as u16)
    } else {
        0xC000u16.wrapping_add(bios_arctan_q14((x << 14) / (-y)) as u16)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gba_bios_arctan2_matches_quadrants_and_needle_buckets() {
        assert_eq!(gba_bios_arctan2(0, 0), 0);
        assert_eq!(gba_bios_arctan2(100, 0), 0);
        assert_eq!(gba_bios_arctan2(0, 100), 0x4000);
        assert_eq!(gba_bios_arctan2(-100, 0), 0x8000);
        assert_eq!(gba_bios_arctan2(0, -100), 0xC000);
        for (dx, dy) in [(144, -48), (-144, 48), (64, 64), (-64, -64), (30, -90)] {
            let hw = gba_bios_arctan2(dx, dy);
            let flt = (((dy as f64).atan2(dx as f64) / core::f64::consts::TAU * 65536.0).round() as i32) as u16;
            let diff = hw.wrapping_sub(flt) as i16;
            assert!(diff.abs() <= 32, "dx={dx} dy={dy} hw={hw:#06x} flt={flt:#06x} diff={diff}");
        }
    }
}

