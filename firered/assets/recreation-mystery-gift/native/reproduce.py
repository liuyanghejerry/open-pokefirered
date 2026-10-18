#!/usr/bin/env python3
"""Verify preserved packets and reproduce native C RAM + retail slices offline.

No network, save-file writes, donor CRC repair or whole ROM output. The caller
supplies the licensed BPRE rev0 ROM and an output directory outside the source
fixtures. Run with --rom /path/to/FireRed.gba --output /tmp/gift-oracle.
"""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess

HERE = Path(__file__).resolve().parent
ROM_SHA256 = "3d0c79f1627022e18765766f6cb5ea067f6b5bf7dca115552189ad65a5c3a8ac"


def sha256(raw):
    return hashlib.sha256(raw).hexdigest()


def reproduce(rom_path, output):
    output = output.resolve()
    if output == HERE or HERE in output.parents:
        raise ValueError("output must be outside the preserved fixture directory")
    output.mkdir(parents=True, exist_ok=True)
    for line in (HERE / "SHA256SUMS").read_text().splitlines():
        expected, name = line.split("  ", 1)
        if sha256((HERE / name).read_bytes()) != expected:
            raise ValueError("preserved fixture hash mismatch: " + name)
    compiler = ["cc", "-std=c11", "-Wall", "-Wextra", "-O2", str(HERE / "original_validation.c"), "-o", str(output / "original-validation")]
    subprocess.run(compiler, check=True)
    results = []
    for name in ["aurora", "mystic"]:
        ram_path = output / (name + "-native-receive-ram.original-c.bin")
        result = subprocess.run([str(output / "original-validation"), str(HERE / (name + "-eng-us.wc3")), str(ram_path)], check=True, text=True, capture_output=True)
        row = json.loads(result.stdout)
        expected = (HERE / (name + "-native-receive-ram.original-c.bin")).read_bytes()
        if ram_path.read_bytes() != expected:
            raise ValueError(name + " original C result differs")
        results.append(dict(card=name, result=row, sha256=sha256(expected)))
    if rom_path:
        raw = rom_path.read_bytes()
        if sha256(raw) != ROM_SHA256:
            raise ValueError("expected the pinned BPRE revision 0 ROM")
        for name, start, length in [("aurora", 0x4894B9, 464), ("mystic", 0x489689, 473)]:
            data = raw[start:start + length]
            if data != (HERE / (name + "-retail-template.bin")).read_bytes():
                raise ValueError(name + " retail slice mismatch")
            (output / (name + "-retail-template.bin")).write_bytes(data)
    (output / "results.json").write_text(json.dumps(results, indent=2) + "\n")
    print(json.dumps(results, indent=2))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rom", type=Path)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    reproduce(args.rom, args.output)
