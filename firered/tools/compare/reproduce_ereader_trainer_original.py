#!/usr/bin/env python3
"""Execute original visiting-trainer validation/name C functions on raw saves."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import struct
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]


def function(source, name):
    match = re.search(r"^void " + re.escape(name) + r"\([^\n]*\)\s*\{", source, re.M)
    if match is None:
        raise ValueError(name)
    begin = source.index("{", match.start())
    depth = 0
    for pos in range(begin, len(source)):
        depth += (source[pos] == "{") - (source[pos] == "}")
        if depth == 0:
            return source[match.start():pos + 1]
    raise ValueError("unclosed " + name)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reference", type=Path)
    parser.add_argument("--output", type=Path, default=ROOT / "assets/ereader_trainer_native")
    args = parser.parse_args()
    source_path = args.reference / "src/battle_tower.c"
    source = source_path.read_text()
    names = ["ClearEReaderTrainer", "ValidateEReaderTrainer", "CopyEReaderTrainerName5"]
    bodies = [function(source, name) for name in names]
    harness = r'''
#include <stdint.h>
#include <stdio.h>
typedef uint8_t u8;
typedef uint32_t u32;
typedef int32_t s32;
#define EOS 255
// The payload is opaque to these functions; preserve its exact native layout.
struct BattleTowerEReaderTrainer {u8 header[4]; u8 name[8]; u8 rest[172]; u32 checksum;};
_Static_assert(sizeof(struct BattleTowerEReaderTrainer) == 0xBC, "trainer size");
struct Save {struct {struct BattleTowerEReaderTrainer ereaderTrainer;} battleTower;};
struct Save saved, *gSaveBlock2Ptr = &saved;
unsigned gSpecialVar_Result;
'''
    harness += "\n\n".join(bodies)
    harness += r'''
int main(void) {
    struct BattleTowerEReaderTrainer *t = &saved.battleTower.ereaderTrainer;
    while (fread(t, 1, sizeof(*t), stdin) == sizeof(*t)) {
        u8 name[6];
        ValidateEReaderTrainer();
        CopyEReaderTrainerName5(name);
        putchar(gSpecialVar_Result);
        fwrite(t, 1, sizeof(*t), stdout);
        fwrite(name, 1, sizeof(name), stdout);
    }
    return ferror(stdin) || ferror(stdout);
}
'''
    def sealed(payload):
        assert len(payload) == 184
        checksum = sum(struct.unpack("<46I", payload)) & 0xFFFFFFFF
        return payload + struct.pack("<I", checksum)

    # Empty (including a nonzero checksum), ordinary, wrapping sum, EOS inside
    # name, and nonempty data whose wrapping sum is zero.
    payload = bytes((i * 73 + 19) & 255 for i in range(184))
    named = bytearray(payload)
    named[4:12] = bytes([0xBB, 255, 0xBC, 0, 0xBD, 0xBE, 0xBF, 0xC0])
    valid = sealed(payload)
    records = [bytes(188), bytes(184) + b"\x01\x00\x00\x00", valid,
               sealed(b"\xff" * 184), sealed(bytes(named)),
               sealed(struct.pack("<II", 1, 0xFFFFFFFF) + bytes(176))]
    # Every payload and checksum byte is independently corrupted.
    for offset in range(188):
        damaged = bytearray(valid)
        damaged[offset] ^= 1
        records.append(bytes(damaged))
    assert len(records) == 194
    with tempfile.TemporaryDirectory() as directory:
        c = Path(directory) / "oracle.c"
        executable = Path(directory) / "oracle"
        c.write_text(harness)
        subprocess.run(["cc", "-std=c11", "-O2", "-fno-strict-aliasing", str(c), "-o", str(executable)], check=True)
        output = subprocess.run([str(executable)], input=b"".join(records), capture_output=True, check=True).stdout
    assert len(output) == len(records) * 195
    fixtures = b"".join(record + output[i * 195:(i + 1) * 195] for i, record in enumerate(records))
    args.output.mkdir(parents=True, exist_ok=True)
    (args.output / "cases.bin").write_bytes(fixtures)
    provenance = {
        "reference_commit": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=args.reference, text=True).strip(),
        "source": "src/battle_tower.c",
        "source_sha256": hashlib.sha256(source_path.read_bytes()).hexdigest(),
        "functions": {name: hashlib.sha256(body.encode()).hexdigest() for name, body in zip(names, bodies)},
        "cases": len(records), "case_bytes": 383,
        "fixture_sha256": hashlib.sha256(fixtures).hexdigest(),
        "scope": "Original C record validity, mutation, and five-byte native name copy; not party selection or battle.",
    }
    (args.output / "provenance.json").write_text(json.dumps(provenance, indent=2) + "\n")
    print(json.dumps(provenance))


if __name__ == "__main__":
    main()
