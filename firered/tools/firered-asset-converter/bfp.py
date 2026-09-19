"""The BGM middle-rung codec: block floating point (M797/M798).

Measured on real songs (docs/regression-m797/notes.md): a 6-bit mantissa with a
4-bit exponent shared by a 16-sample block reaches 32-33 dB SNR, better than
8-bit PCM's 30 dB, for 13 bytes a block (6.5 bits a sample) instead of 16 (8
bits). Encoder here, decoder in `firered-app`'s `audio::decode_bfp`; every step
is integer-only so the two agree bit for bit (the Rust test decodes a fixture
this module wrote and compares it against the samples it also wrote).

Wire format (the WAV carries it with `bits_per_sample = 6`):

    block   16 samples of *one channel*, then the next channel's block, ...
            1 exponent byte (low nibble = the block's shift, high nibble 0)
            12 mantissa bytes: 16 six-bit codes, high code first, four to three
            bytes; the last block of a channel is zero-padded to 16 samples and
            the decoder truncates to the frame count the WAV header carries.
"""

BLOCK = 16
MANTISSA_BITS = 6
MANT_MAX = (1 << (MANTISSA_BITS - 1)) - 1  # 31


def block_exponent(block) -> int:
    """`max(0, bit_length(peak) - 5)`: after the shift the peak needs at most
    six bits (sign included)."""
    peak = 0
    for x in block:
        v = x if x >= 0 else -x
        if v > peak:
            peak = v
    if peak == 0:
        return 0
    e = peak.bit_length() - (MANTISSA_BITS - 1)
    return e if e > 0 else 0


def encode_channel(samples) -> bytes:
    """One channel's samples -> its blocks (13 bytes each)."""
    out = bytearray()
    for i in range(0, len(samples), BLOCK):
        blk = list(samples[i : i + BLOCK])
        blk += [0] * (BLOCK - len(blk))
        e = block_exponent(blk)
        half = 1 << (e - 1) if e else 0
        codes = []
        for x in blk:
            q = (x + half) >> e
            if q > MANT_MAX:
                q = MANT_MAX
            elif q < -MANT_MAX - 1:
                q = -MANT_MAX - 1
            codes.append(q)
        out.append(e)
        pending = 0
        bits = 0
        for q in codes:
            pending = (pending << MANTISSA_BITS) | (q & (MANT_MAX * 2 + 1))
            bits += MANTISSA_BITS
            while bits >= 8:
                bits -= 8
                out.append((pending >> bits) & 0xFF)
    return bytes(out)


def encode(samples, channels: int) -> bytes:
    """Interleaved 16-bit `samples` -> the coded payload (per-channel blocks)."""
    lanes = [[] for _ in range(channels)]
    for i, s in enumerate(samples):
        lanes[i % channels].append(s)
    for lane in lanes:
        while len(lane) % BLOCK:
            lane.append(0)
    per_lane = len(lanes[0]) // BLOCK if channels else 0
    out = bytearray()
    for b in range(per_lane):
        for lane in lanes:
            out += encode_channel(lane[b * BLOCK : (b + 1) * BLOCK])
    return bytes(out)


def decode_channel(payload: bytes, blocks: int):
    samples = []
    pos = 0
    for _ in range(blocks):
        e = payload[pos] & 0x0F
        pos += 1
        codes = []
        pending = 0
        bits = 0
        while len(codes) < BLOCK:
            pending = (pending << 8) | payload[pos]
            pos += 1
            bits += 8
            while bits >= MANTISSA_BITS and len(codes) < BLOCK:
                bits -= MANTISSA_BITS
                q = (pending >> bits) & (MANT_MAX * 2 + 1)
                if q > MANT_MAX:
                    q -= MANT_MAX * 2 + 2
                codes.append(q)
        for q in codes:
            v = q << e
            samples.append(32767 if v > 32767 else (-32768 if v < -32768 else v))
    return samples


def decode(payload: bytes, channels: int, frames: int):
    """The inverse. The blocks are **interleaved block by block** (lane 0's
    first block, lane 1's first block, lane 0's second, …) — the layout
    `encode` writes; a lane-major reader would swap the channels' blocks from
    the second one on (found by the stereo SNR test, M800)."""
    per_lane = (frames + BLOCK - 1) // BLOCK
    lanes = [[] for _ in range(channels)]
    pos = 0
    for _ in range(per_lane):
        for lane in lanes:
            lane.extend(decode_channel(payload[pos : pos + 13], 1))
            pos += 13
    out = []
    for i in range(frames):
        for lane in lanes:
            out.append(lane[i])
    return out


def snr_db(source, coded) -> float:
    import math

    n = min(len(source), len(coded))
    if n == 0:
        return 0.0
    sig = sum(s * s for s in source[:n])
    err = sum((source[i] - coded[i]) ** 2 for i in range(n))
    if err == 0:
        return 99.0
    if sig == 0:
        return -99.0
    return 10.0 * math.log10(sig / err)
