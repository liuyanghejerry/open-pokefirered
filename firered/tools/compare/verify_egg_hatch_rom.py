#!/usr/bin/env python3
"""Regenerate hatch framebuffer checks from retail BPRE, without audio devices.

Normal use verifies the retained hashes; --write updates the fixture. Only
hashes and provenance survive: the isolated ROM, frames, logs and battery are
temporary. --output retains those files for a deliberate visual investigation.
The ignored egg_hatch_rom_frame_capture test can export matching app frames.
Use --naming for the naming keyboard's complete entry-to-fade fixture.
"""
import argparse
from collections import Counter
import csv
import hashlib
import io
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
FIXTURE = ROOT / "firered/crates/firered-app/tests/fixtures/egg_hatch"
PROBE = ROOT / "firered/tools/mgba/egg_hatch_probe.lua"
NAMING_PROBE = ROOT / "firered/tools/mgba/egg_hatch_naming_probe.lua"
LOADING_PROBE = ROOT / "firered/tools/mgba/naming_load_probe.lua"
STATE = ROOT / "assets/local-checkpoints/gba/b8880af2b50968c32856672e30021c01cce1c6ee55eb5ca8df49940170c21e2b.ss1"
ROM_SHA1 = "41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc"
CASES = [("FEAROW", 22, 0), ("PIKACHU", 25, 1),
         ("SQUIRTLE", 7, 0x12345678), ("WINGULL", 309, 0xFFFFFFFF)]


def frame_hash(path):
    """FNV-1a over RGB555 pixel values, one u16 value per multiplication."""
    with Image.open(path) as image:
        assert image.size == (240, 160)
        pixels = image.convert("RGB").tobytes()
    value = 0xCBF29CE484222325
    for i in range(0, len(pixels), 3):
        rgb = (pixels[i] >> 3) | ((pixels[i+1] >> 3) << 5) | ((pixels[i+2] >> 3) << 10)
        value = ((value ^ rgb) * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return f"{value:016x}"


def capture(args, output):
    rows = []
    timings = []
    for case, (name, species, seed) in enumerate(CASES):
        directory = output / name.lower()
        directory.mkdir()
        rom = directory / "rom.gba"
        shutil.copyfile(args.rom, rom)
        env = dict(os.environ, HATCH_STATE=str(args.state.resolve()),
                   HATCH_OUT=str(directory), HATCH_SPECIES=str(species), HATCH_SEED=str(seed))
        with (directory / "probe.log").open("w") as log:
            result = subprocess.run([str(args.mgba.resolve()), str(rom), str(PROBE)],
                                    env=env, stdout=log, stderr=subprocess.STDOUT, timeout=30)
        assert result.returncode == 0, (directory / "probe.log").read_text()[-2000:]
        with (directory / "trace.csv").open() as trace:
            frames = list(csv.DictReader(trace))
        assert frames[306]["phase"] == "4", "first cry callback differs"
        selected = [("animation", frame) for frame in range(1, 308)]
        # The instant text printer can overrun a retail VBlank. These two
        # stable windows are phase-anchored, not claims of equal later timing.
        for kind, phase in [("hatched", "6"), ("nickname", "10")]:
            matches = [row for row in frames if row["phase"] == phase]
            assert len(matches) >= 3, f"{name}: missing {kind} window"
            selected.append((kind, int(matches[2]["frame"])))
        for kind, frame in selected:
            rows.append([case, kind, frame, frame_hash(directory / f"rom-{frame:04}.png")])
        transitions = {}
        for row in frames:
            transitions.setdefault(row["phase"], int(row["frame"]))
        timings.append({"species": name, "seed": seed, "phase_entry_frames": transitions})
        print(f"{name}: {len(selected)} full-frame RGB555 hashes from retail ROM", flush=True)
    buffer = io.StringIO(newline="")
    writer = csv.writer(buffer, lineterminator="\n")
    writer.writerow(["case", "stage", "rom_frame", "hash"])
    writer.writerows(rows)
    return buffer.getvalue(), timings


def capture_naming(args, output):
    rows, timings = [], []
    for case, count in [("cursor", 105), ("swap", 105), ("pages", 195),
                        ("held", 105), ("pulse", 105)]:
        directory = output / case
        directory.mkdir()
        rom = directory / "rom.gba"
        shutil.copyfile(args.rom, rom)
        env = dict(os.environ, HATCH_STATE=str(args.state.resolve()),
                   HATCH_OUT=str(directory), HATCH_PROBE=str(PROBE),
                   HATCH_NAMING_CASE=case, HATCH_SPECIES="25", HATCH_SEED="1")
        with (directory / "probe.log").open("w") as log:
            result = subprocess.run([str(args.mgba.resolve()), str(rom), str(NAMING_PROBE)],
                                    env=env, stdout=log, stderr=subprocess.STDOUT, timeout=30)
        assert result.returncode == 0, (directory / "probe.log").read_text()[-2000:]
        with (directory / "naming-trace.csv").open() as trace:
            frames = list(csv.DictReader(trace))
        ready = next(int(row["frame"]) for row in frames if row["phase"] == "2")
        for frame in range(ready + count):
            rows.append([case, frame - ready, frame, frame_hash(directory / f"naming-{frame:04}.png")])
        # A remains held throughout loading, so equal repeat counters show
        # that ReadKeys did not run in the unfinished callback. Exclude the
        # first press, which loads the repeat counter rather than decrementing.
        load_pauses = [int(current["frame"]) for previous, current in zip(frames, frames[1:])
                       if 2 <= int(current["frame"]) < ready
                       and previous["key_counter"] == current["key_counter"]]
        pauses = [int(current["frame"]) for previous, current in zip(frames, frames[1:])
                  if int(current["frame"]) >= ready and current["arrow_delay"] != "-1"
                  and (previous["arrow_delay"], previous["arrow_phase"])
                  == (current["arrow_delay"], current["arrow_phase"])]
        transitions = []
        for row in frames:
            state = (row["callback"], row["phase"])
            if not transitions or state != tuple(transitions[-1][1:]):
                transitions.append([int(row["frame"]), *state])
        timings.append({"case": case, "input_ready": ready, "transitions": transitions,
                        "loader_input_pauses": load_pauses,
                        "sprite_callback_pauses_after_ready": pauses})
        print(f"{case}: {ready + count} full-frame naming hashes; loader pauses {load_pauses}; deck pauses {pauses}", flush=True)
    buffer = io.StringIO(newline="")
    writer = csv.writer(buffer, lineterminator="\n")
    writer.writerow(["case", "offset", "rom_frame", "hash"])
    writer.writerows(rows)
    return buffer.getvalue(), timings


def capture_loading(args, output):
    rom = output / "rom.gba"
    shutil.copyfile(args.rom, rom)
    env = dict(os.environ, HATCH_STATE=str(args.state.resolve()),
               HATCH_OUT=str(output), HATCH_PROBE=str(PROBE), HATCH_SEED="1")
    with (output / "probe.log").open("w") as log:
        result = subprocess.run([str(args.mgba.resolve()), str(rom), str(LOADING_PROBE)],
                                env=env, stdout=log, stderr=subprocess.STDOUT, timeout=600)
    assert result.returncode == 0, (output / "probe.log").read_text()[-2000:]
    actual = (output / "loading.csv").read_text()
    rows = list(csv.DictReader(io.StringIO(actual)))
    assert len(rows) == 386
    assert {int(row["species"]) for row in rows} == set(range(1, 252)) | set(range(277, 412))
    timings = {key: dict(sorted(Counter(row[key] for row in rows).items()))
               for key in ["ready", "pause_count", "fade_start", "loader_ready"]}
    print(f"386 original loader profiles: {timings}", flush=True)
    return actual, timings


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rom", type=Path, default=ROOT / "assets/Pokemon - Fire Red.GBA")
    parser.add_argument("--state", type=Path, default=STATE)
    parser.add_argument("--mgba", type=Path, default=Path("/tmp/mgba-headless"))
    parser.add_argument("--output", type=Path)
    parser.add_argument("--write", action="store_true")
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--naming", action="store_true")
    modes.add_argument("--naming-load", action="store_true",
                       help="profile loading through actual hatches for all 386 species")
    args = parser.parse_args()
    assert hashlib.sha1(args.rom.read_bytes()).hexdigest() == ROM_SHA1, "retail BPRE rev0 required"
    assert hashlib.sha256(args.state.read_bytes()).hexdigest() == STATE.stem, "pinned field checkpoint required"
    with tempfile.TemporaryDirectory(prefix="firered-hatch-rom-") as temporary:
        output = args.output.resolve() if args.output else Path(temporary)
        output.mkdir(parents=True, exist_ok=True)
        capture_fn = capture_loading if args.naming_load else capture_naming if args.naming else capture
        actual, timings = capture_fn(args, output)
    stem = "loading" if args.naming_load else "naming" if args.naming else "graphics"
    probe = LOADING_PROBE if args.naming_load else NAMING_PROBE if args.naming else PROBE
    hash_key = "trace_sha256" if args.naming_load else "graphics_sha256"
    fixture = FIXTURE / f"{stem}.csv"
    provenance = FIXTURE / f"{stem}-provenance.json"
    scope = (
        "All 386 native species enter naming through the original hatch/cry/fanfare/text flow, "
        "from the pinned field checkpoint with hatch-animation RNG seed 1. "
        "ReadKeys repeat-counter pauses and state transitions measure synchronous CPU work. "
        "These are source observations, not proof that the app reproduces the variable extra VBlank. "
        "Other incoming CPU/audio phases, personalities and genders are outside this profile."
        if args.naming_load else
        "Full 240x160 RGB555 frames starting at the nickname YES prompt, before entering naming. "
        "All 820 frames from five complete entry-to-fade sequences: cursor/delete, one page swap, "
        "all three pages, a key held through deck rendering, and a pulse inside its unsampled interval. "
        "Includes initial loading and DrawKeyboardPageOnDeck's hardware overruns, with independent ReadKeys pauses; "
        "no excluded pixels or intermediate frames and no timing realignment after entry. "
        "Return-to-field rendering is outside this visual proof. "
        "The probe also asserts delayed nickname commit and freed naming ownership in every run."
        if args.naming else
        "Four species/seeds; all 307 full 240x160 RGB555 frames from CB2_EggHatch_1 entry through its first cry, plus each hatched message and nickname-choice window after three callbacks in that phase. No excluded pixels. The latter snapshots do not prove matching post-cry timing: the ROM's instant printer may overrun a VBlank. Field loader, naming keyboard, return and audio output are outside these image checks."
    )
    if args.write:
        fixture.write_text(actual)
        metadata = {
            "rom_sha1": ROM_SHA1, "state_sha256": STATE.stem,
            "probe_sha256": hashlib.sha256(probe.read_bytes()).hexdigest(),
            hash_key: hashlib.sha256(actual.encode()).hexdigest(),
            "scope": scope,
            "timings": timings,
        }
        if args.naming or args.naming_load:
            metadata["hatch_probe_sha256"] = hashlib.sha256(PROBE.read_bytes()).hexdigest()
        provenance.write_text(json.dumps(metadata, indent=2) + "\n")
    else:
        expected = json.loads(provenance.read_text())
        assert expected["probe_sha256"] == hashlib.sha256(probe.read_bytes()).hexdigest()
        if args.naming or args.naming_load:
            assert expected["hatch_probe_sha256"] == hashlib.sha256(PROBE.read_bytes()).hexdigest()
        assert expected[hash_key] == hashlib.sha256(fixture.read_bytes()).hexdigest()
        assert fixture.read_text() == actual, "retail hatch framebuffer fixture differs"
        assert expected["timings"] == timings, "retail phase timing differs"
    print("PASS: 386 original hatch-to-naming loading profiles" if args.naming_load else
          "PASS: 820 retail naming framebuffer hashes (complete entry-to-fade)" if args.naming else
          "PASS: 1,236 retail framebuffer hashes; 1,228 frame-aligned plus 8 phase-anchored snapshots")


if __name__ == "__main__":
    main()
