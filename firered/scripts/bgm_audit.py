#!/usr/bin/env python3
"""Audit the rendered BGM set (`assets/bgm/`) — M1056's own gate.

M1056 made the converter plan the songs *bandwidth first*: the BFP rung tops
out at the ROM's own mixer rate (`SOUND_MODE_FREQ_13379`, src/m4a.c:79) for
1.625 bytes a stereo frame, so it is both the widest and the cheapest rung, and
every song the cap holds there takes it. This checks what landed:

  * the planner's rule, on its own table of durations and caps — bandwidth
    first, BFP before the 16-bit ladder, and never a rung wider than the cap
    can hold;
  * every song in `assets/bgm/index.json`: 13379 Hz, 6-bit BFP, the file is
    exactly its coded blocks + the 44-byte header, the WAV header on disk
    agrees with the index, the loop lies inside the file and
    `loop_start_frame + loop_frames == frames`;
  * the set: 91 songs, nothing skipped, under the converter's 64 MiB cap;
  * the intro ledger: how much intro the sequences have (from each song's tick
    span) against how much of it the files carry — the gap M1056 could not
    close (the loops alone are 60.8 MiB of the 64 MiB budget).

Exit status is 1 when anything is off, so it can sit in a battery.

Usage:  python3 scripts/bgm_audit.py [assets-root]
"""
import json
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CONVERTER = ROOT / "tools" / "firered-asset-converter"
sys.path.insert(0, str(CONVERTER))

import convert  # noqa: E402  (the planner is the thing under test)

TOTAL_CAP = 64 * 1024 * 1024
TOP_RATE = 13379
BFP_BITS = 6
BFP_BYTES_PER_FRAME = 1.625

failures: list[str] = []


def check(ok: bool, what: str) -> None:
    if not ok:
        failures.append(what)


def check_planner_rule() -> None:
    """`plan_bgm_format`'s rule, on cases that pin each branch of it."""
    # (seconds, cap) -> what the rule must answer.
    cases = [
        # Short and long loops alike take the BFP top rung while it fits: the
        # 30 s case is exactly the one the old 16-bit-first rule kept at 8 kHz.
        ((30.0, 1 << 20), (13379, 6)),
        ((30.0, 3 << 20), (13379, 6)),
        ((120.0, 3 << 20), (13379, 6)),
        # The credits: whole-piece 249 s loop under its own 8 MB cap.
        ((249.181, 8 << 20), (13379, 6)),
        # A loop 4 kHz/BFP cannot hold steps *down* the BFP ladder, not onto
        # the 16-bit one (bandwidth stays the priority while any rung fits).
        ((600.0, 4_000_000), (4000, 6)),
        # Nothing fits: the old floor (and the caller's guardrail is what
        # catches it — no song in the set is here).
        ((600.0, 1 << 20), (2000, 16)),
    ]
    for (secs, cap), want in cases:
        got = convert.plan_bgm_format(secs, cap)
        check(got == want, f"plan_bgm_format({secs}, {cap}) = {got}, want {want}")

    # The rule's own property: the answer is the widest rung whose coded size
    # fits the cap, and BFP beats the 16-bit rung of the same width. The floor
    # of both ladders (4 kHz BFP / 2 kHz 16-bit) is the one case where the
    # answer may exceed the cap — the planner then returns its floor and the
    # caller's guardrail catches it (no song in the set is here).
    for secs in (1, 5, 17, 30, 61, 105, 140, 249.181, 300):
        for cap in (64 << 10, 256 << 10, 1 << 20, 2 << 20, 3 << 20, 8 << 20):
            rate, bits = convert.plan_bgm_format(secs, cap)
            per_frame = BFP_BYTES_PER_FRAME if bits == BFP_BITS else 4.0
            floor = min(
                secs * convert.BGM_RATE_LADDER_8BIT[-1] * BFP_BYTES_PER_FRAME + 44,
                secs * convert.BGM_RATE_LADDER[-1] * 4 + 44,
            )
            check(
                secs * rate * per_frame + 44 <= cap + 1e-6 or floor > cap,
                f"plan_bgm_format({secs}, {cap}) = ({rate}, {bits}) does not fit",
            )
            for wider in (13379, 12000, 10000, 8000, 6000, 5000, 4000):
                if wider <= rate:
                    continue
                check(
                    secs * wider * BFP_BYTES_PER_FRAME + 44 > cap,
                    f"plan_bgm_format({secs}, {cap}) = ({rate}, {bits}) "
                    f"skipped a fitting rung at {wider} Hz",
                )


def audit(root: Path) -> None:
    bgm = root / "bgm"
    index = json.loads((bgm / "index.json").read_text())
    songs = index["songs"]
    check(len(songs) == 91, f"the index holds {len(songs)} songs, want 91")
    check(index["skipped"] == [], f"the index skips {index['skipped']}")
    check(
        index["total_bytes_cap"] == TOTAL_CAP,
        f"the index's total cap is {index['total_bytes_cap']}",
    )
    caps = {o["label"]: o["bytes"] for o in index["song_cap_overrides"]}

    total = 0
    intro_songs = 0
    intro_want = 0.0
    intro_have = 0.0
    rows = []
    for s in songs:
        label = s["label"]
        cap = caps.get(label, index["song_bytes_cap"])
        raw = (bgm / f"{label}.wav").read_bytes()
        total += len(raw)

        check(s["rate"] == TOP_RATE, f"{label}: rate {s['rate']} (want {TOP_RATE})")
        check(s["bits"] == BFP_BITS, f"{label}: bits {s['bits']} (want {BFP_BITS} BFP)")
        check(len(raw) == s["bytes"], f"{label}: {len(raw)} bytes on disk, {s['bytes']} indexed")
        check(len(raw) <= cap, f"{label}: {len(raw)} bytes over its {cap}-byte cap")

        # The file is exactly its coded blocks plus the header (M800's padding:
        # whole 16-frame blocks a channel, 13 bytes each).
        coded = -(-s["frames"] // 16) * 26 + 44
        check(coded == len(raw), f"{label}: {coded} bytes of blocks, {len(raw)} on disk")

        # The WAV header itself agrees with the index (`bits == 6` is the BFP
        # marker the codec writes into `bits_per_sample`).
        _, channels, rate, _, _, bits = struct.unpack("<HHIIHH", raw[20:36])
        data_len = struct.unpack("<I", raw[40:44])[0]
        check((channels, rate, bits) == (2, s["rate"], s["bits"]), f"{label}: header {rate}/{bits}")
        check(data_len == len(raw) - 44, f"{label}: data chunk {data_len}")
        check(
            data_len // 26 * 16 == s["frames"],
            f"{label}: {data_len} bytes of blocks are not {s['frames']} frames",
        )

        # The loop's own window inside the file (M1056).
        check(
            s["loop_start_frame"] + s["loop_frames"] == s["frames"],
            f"{label}: loop_start_frame + loop_frames != frames",
        )
        check(s["loop_frames"] > 0, f"{label}: an empty loop")
        check(s["loop_end_tick"] > s["loop_start_tick"], f"{label}: an empty tick span")
        if s["loop_start_tick"] == 0:
            check(s["loop_start_frame"] == 0, f"{label}: `[` at tick 0 but frame {s['loop_start_frame']}")

        # The intro ledger: the sequence's own `[` offset, at the tempo the
        # loop's own length implies (constant inside a loop — the estimate
        # M1056's notes use).
        span = s["loop_end_tick"] - s["loop_start_tick"]
        intro = s["loop_seconds"] / span * s["loop_start_tick"]
        intro_want += intro
        intro_have += s["loop_start_frame"] / s["rate"] if s["rate"] else 0.0
        if intro > 0.005:
            intro_songs += 1
        rows.append((label, len(raw), s["frames"], s["loop_start_frame"], intro))

    check(total == index["total_bytes"], f"the set is {total} bytes, index says {index['total_bytes']}")
    check(total <= TOTAL_CAP, f"the set is {total / 1048576:.2f} MiB, over the 64 MiB cap")

    print(f"91 songs? {len(songs)}   total {total} bytes = {total / 1048576:.2f} MiB "
          f"of {TOTAL_CAP / 1048576:.0f} MiB ({(total / TOTAL_CAP) * 100:.1f}%)")
    print(f"rates: {sorted({s['rate'] for s in songs})}   "
          f"depths: {sorted({s['bits'] for s in songs})}")
    print(f"intros: {intro_songs} songs carry one, {intro_want:.1f} s of sequence; "
          f"the files hold {intro_have:.1f} s of it "
          f"({intro_want - intro_have:.1f} s dropped — 64 MiB cannot hold both, "
          f"docs/regression-m1056/notes.md)")
    biggest = max(songs, key=lambda s: s["bytes"])
    print(f"largest: {biggest['label']} {biggest['bytes']} bytes "
          f"({biggest['seconds']} s @{biggest['rate']} Hz)")
    print(f"{'label':28} {'bytes':>9} {'frames':>9} {'loop@':>7} {'intro_s':>8}")
    for label, size, frames, loop_at, intro in rows:
        print(f"{label:28} {size:>9} {frames:>9} {loop_at:>7} {intro:>8.2f}")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "assets"
    check((root / "bgm" / "index.json").exists(), f"{root / 'bgm' / 'index.json'} is missing")
    if failures:
        for f in failures:
            print(f"FAIL: {f}")
        return 1
    check_planner_rule()
    audit(root)
    if failures:
        for f in failures:
            print(f"FAIL: {f}")
        return 1
    print("bgm_audit: ok (planner rule, 91 songs, 64 MiB, loop points, intro ledger)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
