#!/usr/bin/env python3
"""Run nine controlled BPRE CPU cases; never update repository fixtures."""
import argparse
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
import struct
import subprocess
import tempfile

NAMES = ["gym", "elite_four", "champion", "trainer", "pending_input", "stopped",
         "overflow", "full_actions", "champion_padding"]
ROM_SHA1 = "41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc"
STATE_SHA256 = "c70a871c8444527dd7c01e77937b7691b37a0196427d34f6e3768a67b14bd00b"

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rom", type=Path, required=True)
    parser.add_argument("--state", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--mgba-root", type=Path, default=Path("/tmp/pokefirered-rom-tools/unpack/usr"))
    args = parser.parse_args()
    repo = Path(__file__).resolve().parents[2]
    assert hashlib.sha1(args.rom.read_bytes()).hexdigest() == ROM_SHA1
    assert hashlib.sha256(args.state.read_bytes()).hexdigest() == STATE_SHA256
    output = args.output.resolve(); output.mkdir(parents=True, exist_ok=True)
    fixtures = repo / "docs/regression-quest-log-deferred-rom"
    lib = args.mgba_root / "lib/x86_64-linux-gnu"
    env = dict(os.environ, LD_LIBRARY_PATH=str(lib) + ":" + os.environ.get("LD_LIBRARY_PATH", ""))
    with tempfile.TemporaryDirectory(prefix="cpu-", dir=output) as temp:
        isolated = Path(temp); rom = isolated / "rom.gba"; shutil.copyfile(args.rom, rom)
        binary = isolated / "probe"
        with (output / "build.log").open("w") as log:
            subprocess.run(["cc", str(repo / "tools/compare/quest_log_deferred_cpu.c"), "-o", str(binary),
                "-I" + str(args.mgba_root / "include"), "-L" + str(lib), "-Wl,-rpath-link," + str(lib), "-lmgba"],
                env=env, stdout=log, stderr=subprocess.STDOUT, check=True, timeout=30)
        with (output / "probe.log").open("w") as log:
            subprocess.run([str(binary), str(rom), str(args.state.resolve()), str(output)],
                env=env, stdout=log, stderr=subprocess.STDOUT, check=True, timeout=30)
        assert hashlib.sha1(rom.read_bytes()).hexdigest() == ROM_SHA1, "ROM opcodes changed"
    rows = list(csv.DictReader((output / "phases.csv").read_text().splitlines()))
    assert (output / "phases.csv").read_bytes() == (fixtures / "phases.csv").read_bytes()
    reports = []
    for name in NAMES:
        phases = [r for r in rows if r["case"] == name]
        assert [r["phase"] for r in phases] == ["before", "event_written", "wait_written",
            "deferred_cleared", "before_scene_end", "finished", "after"]
        before, event, wait, cleared, end, finished, after = phases
        index = 32 if name == "full_actions" else 3 if name == "pending_input" else 2
        assert int(before["action_index"]) == index
        assert int(event["action_index"]) == (2 if name == "stopped" else index)
        index = int(event["action_index"]) + 1
        assert int(wait["action_index"]) == index
        assert cleared["deferred_id"] == "0"
        assert after["pointer"] == "00000000" and after["quest_state"] == "0"
        assert after["scene_cursor"] == "1" and after["action_index"] == str(index)
        expected_flush = 2 if name in ["overflow", "full_actions"] else index
        assert after["flush_start"] == str(expected_flush)
        script = (output / (name + "-script.bin")).read_bytes()
        assert len(script) == 256 and script == (fixtures / (name + "-script.bin")).read_bytes()
        prefix = bytes([2, 0, 0, 0, 0, 0, 0, 0] + [0] * 8)
        champion = name in ["champion", "champion_padding"]
        event_id = 30 if name == "gym" else 32 if name == "elite_four" else 33 if champion else 34
        header = 0x2021 if champion else event_id
        payload = bytes([150, 0, 6, 0, 2, 0xab if name == "champion_padding" else 0]) if champion else bytes([150, 0, 6, 0, 0x34, 0x12, 88, 2])
        expected = prefix + struct.pack("<HH", header, int(event["action_index"])) + payload + bytes([41, 0, 1, 0])
        if name == "overflow":
            assert script == (output / "overflow-before.bin").read_bytes()
            assert event["pointer"] == wait["pointer"] == end["pointer"] == "00000000"
        elif name == "full_actions":
            expected += bytes([0, 0, 0, 0, 0x41, 0, 0, 0]) * 28
            assert script == expected and end["pointer"] == "00000000"
        else:
            if name == "pending_input": expected += bytes([0, 0, 0, 0, 0x41, 0, 0, 0])
            expected += bytes([0, 0, 255, 255, 0, 0, 0, 0, 39, 0])
            assert script == expected + bytes(256 - len(expected))
            assert int(end["offset"]) == len(expected) - 2
        if name == "stopped":
            scene = (output / "stopped-scene.bin").read_bytes()
            assert struct.unpack_from("<H", scene, 0x268 + 17 * 2)[0] == 0x1234
        reports.append(dict(case=name, script_sha256=hashlib.sha256(script).hexdigest(),
                            final_action_index=index, final_flush_start=expected_flush))
    assert hashlib.sha1(args.rom.read_bytes()).hexdigest() == ROM_SHA1
    assert hashlib.sha256(args.state.read_bytes()).hexdigest() == STATE_SHA256
    summary = dict(rom_sha1=ROM_SHA1, state_sha256=STATE_SHA256, cases=reports,
        scope="Original Thumb CPU functions with controlled isolated RAM; not natural battle or recap UI playback",
        original_rom_and_state_unchanged=True, rom_opcodes_unchanged=True)
    (output / "verification.json").write_text(json.dumps(summary, indent=2) + "\n")
    print("Quest Log deferred ROM: 9 CPU cases and native phase/script fixtures verified")

if __name__ == "__main__":
    main()
