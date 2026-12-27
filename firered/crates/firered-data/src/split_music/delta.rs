//! A reversible filter before gzip. Each stereo BFP6 block has two exponent
//! bytes and 16 pairs of six-bit mantissas. Keep the exponents intact and
//! group small successive changes in left and right-minus-left for DEFLATE.
//! All mantissa arithmetic is modulo 64. No resampling or quantization.
pub const BLOCK: usize = 26;
pub const FILTERED: usize = 34;

#[allow(dead_code)] // Only the asset builder encodes.
pub fn encode(input: &[u8]) -> Vec<u8> {
    assert_eq!(input.len() % BLOCK, 0);
    let blocks = input.len() / BLOCK;
    let mut output = vec![0; blocks * FILTERED];
    let (exponents, deltas) = output.split_at_mut(2 * blocks);
    let (left, side) = deltas.split_at_mut(16 * blocks);
    let (mut prev_l, mut prev_r) = (0u8, 0u8);
    for (i, block) in input.chunks_exact(BLOCK).enumerate() {
        exponents[i * 2] = block[0];
        exponents[i * 2 + 1] = block[13];
        for group in 0..4 {
            let start = 1 + group * 3;
            let word = |p| u32::from_be_bytes([0, block[p], block[p + 1], block[p + 2]]);
            let (l, r) = (word(start), word(start + 13));
            for j in 0..4 {
                let n = 16 * i + 4 * group + j;
                let shift = 18 - 6 * j;
                let (l, r) = ((l >> shift) as u8, (r >> shift) as u8);
                left[n] = l.wrapping_sub(prev_l) & 63;
                side[n] = r.wrapping_sub(prev_r).wrapping_sub(left[n]) & 63;
                (prev_l, prev_r) = (l, r);
            }
        }
    }
    output
}

pub fn decode(input: &[u8], output: &mut [u8]) {
    let blocks = output.len() / BLOCK;
    assert_eq!(input.len(), blocks * FILTERED);
    let (exponents, deltas) = input.split_at(2 * blocks);
    let (left, side) = deltas.split_at(16 * blocks);
    let (mut l, mut r) = (0u8, 0u8);
    for (i, block) in output.chunks_exact_mut(BLOCK).enumerate() {
        block[0] = exponents[i * 2];
        block[13] = exponents[i * 2 + 1];
        for group in 0..4 {
            let (mut a, mut b) = (0u32, 0u32);
            for j in 0..4 {
                let n = 16 * i + 4 * group + j;
                l = l.wrapping_add(left[n]) & 63;
                r = r.wrapping_add(left[n]).wrapping_add(side[n]) & 63;
                a = (a << 6) | u32::from(l);
                b = (b << 6) | u32::from(r);
            }
            let start = 1 + 3 * group;
            block[start..start + 3].copy_from_slice(&a.to_be_bytes()[1..]);
            block[start + 13..start + 16].copy_from_slice(&b.to_be_bytes()[1..]);
        }
    }
}
