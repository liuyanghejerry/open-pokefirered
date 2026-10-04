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
  * the set: 91 songs, nothing skipped, under the converter's 64 MiB cap —
    counting each WAV once, since M1071 made the index a label -> file mapping
    (three renders are shared by two labels each);
  * every row's `file`: its own WAV, or another label's — and then the two rows
    are the same render, so every audio field matches;
  * the intro ledger (M1071): the render starts at tick 0, so a song whose `[`
    is not at tick 0 carries its intro in the file and `loop_start_frame` is
    that intro's own frames — the whole 282 s is there, against the index's
    constant-tempo estimate of 279.9 s.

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
    by_label = {s["label"]: s for s in songs}

    intro_songs = 0
    intro_want = 0.0
    intro_have = 0.0
    files: dict[str, int] = {}
    rows = []
    for s in songs:
        label = s["label"]
        cap = caps.get(label, index["song_bytes_cap"])
        # The row plays the *file* it names (M1071 — before that the name was
        # the label's own, which is no longer true for a deduped row).
        path = bgm / s["file"]
        check(path.is_file(), f"{label}: {s['file']} is not on disk")
        if not path.is_file():
            continue
        raw = path.read_bytes()
        files.setdefault(s["file"], len(raw))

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

        # The intro ledger: the sequence's own `[` offset, at the tempo the
        # loop's own length implies (constant inside a loop — the estimate
        # M1056's notes use).
        span = s["loop_end_tick"] - s["loop_start_tick"]
        intro = s["loop_seconds"] / span * s["loop_start_tick"]
        intro_want += intro
        intro_have += s["loop_start_frame"] / s["rate"] if s["rate"] else 0.0
        if intro > 0.005:
            intro_songs += 1

        # M1071: the render starts at tick 0, so a song whose `[` is not at
        # tick 0 *carries* its intro — the frames before the loop are its own
        # samples. How many: `round(secs([) * rate)` off the tempo map, which
        # the index does not carry, so this is a band against the index's own
        # constant-tempo estimate, not an equality — the widest gap in the set
        # is `mus_silph`'s intro, which runs slower than its loop (3.68 s
        # against 2.94 s, +25%). The band is the gross-error guard; the exact
        # frame is what the converter plans before it renders.
        if s["loop_start_tick"] == 0:
            check(s["loop_start_frame"] == 0, f"{label}: `[` at tick 0 but frame {s['loop_start_frame']}")
        else:
            got = s["loop_start_frame"] / s["rate"]
            check(
                s["loop_start_frame"] > 0,
                f"{label}: `[` at tick {s['loop_start_tick']} but the file starts at the loop",
            )
            check(
                abs(got - intro) <= 0.5 * intro + 0.25,
                f"{label}: {got:.2f} s of intro in the file, the estimate says {intro:.2f}",
            )
        rows.append((label, s["file"], len(raw), s["frames"], s["loop_start_frame"], intro))

    # Each WAV once (M1071: a deduped row names another label's file).
    total = sum(files.values())
    check(total == index["total_bytes"], f"the set is {total} bytes, index says {index['total_bytes']}")
    check(total <= TOTAL_CAP, f"the set is {total / 1048576:.2f} MiB, over the 64 MiB cap")
    check(len(files) < len(songs), "no WAV is shared — the label -> file mapping saved nothing")

    # …and the intros add up: the files carry what the sequences have, to the
    # tempo-map difference between the two ledgers (2.2 s over the whole set,
    # both directions — the band above is per song, this one is the total).
    check(
        abs(intro_have - intro_want) <= 4.0,
        f"the files hold {intro_have:.1f} s of intro, the estimate says {intro_want:.1f}",
    )
    check(intro_songs == 56, f"{intro_songs} songs carry an intro, want 56")

    # The mapping's own rule (M1071): a row's `file` is either its own WAV or
    # another label's — and rows that share one are the same render, so every
    # audio field has to match. Two labels, one file, one set of samples.
    audio = ("rate", "bits", "channels", "frames", "seconds", "loop_start_tick",
             "loop_end_tick", "loop_seconds", "loop_start_frame", "loop_frames")
    for s in songs:
        if s["file"] == f"{s['label']}.wav":
            continue
        owner = s["file"][: -len(".wav")]
        check(owner in by_label, f"{s['label']}: {s['file']} is no label's own WAV")
        if owner not in by_label:
            continue
        check(
            by_label[owner]["file"] == s["file"],
            f"{s['label']}: {owner} does not render {s['file']}",
        )
        for k in audio:
            check(
                s.get(k) == by_label[owner].get(k),
                f"{s['label']}: {k} is {s.get(k)}, {owner}'s is {by_label[owner].get(k)}",
            )

    print(f"91 songs? {len(songs)}   total {total} bytes = {total / 1048576:.2f} MiB "
          f"of {TOTAL_CAP / 1048576:.0f} MiB ({(total / TOTAL_CAP) * 100:.1f}%)")
    print(f"rates: {sorted({s['rate'] for s in songs})}   "
          f"depths: {sorted({s['bits'] for s in songs})}")
    print(f"files: {len(files)} WAVs for {len(songs)} songs — "
          f"{len(songs) - len(files)} rows play another label's render (M1071)")
    print(f"intros: {intro_songs} songs carry one, {intro_want:.1f} s of sequence "
          f"(the constant-tempo estimate); the files hold {intro_have:.1f} s "
          f"— every intro is rendered (M1071)")
    biggest = max(songs, key=lambda s: s["bytes"])
    print(f"largest: {biggest['label']} {biggest['bytes']} bytes "
          f"({biggest['seconds']} s @{biggest['rate']} Hz)")
    print(f"{'label':26} {'file':26} {'bytes':>9} {'frames':>9} {'loop@':>7} {'intro_s':>8}")
    for label, file, size, frames, loop_at, intro in rows:
        print(f"{label:26} {file:26} {size:>9} {frames:>9} {loop_at:>7} {intro:>8.2f}")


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
    print("bgm_audit: ok (planner rule, 91 songs, 64 MiB, loop points, intros, "
          "label -> file mapping)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
