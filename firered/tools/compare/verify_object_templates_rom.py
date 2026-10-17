#!/usr/bin/env python3
"""Read-only BPRE rev0 verification of Pallet Town's full object templates.

Match all native map.json fields, including the localId order and zero padding,
while independently checking script-pointer words. This verifies ROM templates,
not a running CPU's saved object array.
"""
import argparse
import hashlib
import json
import re
import struct
from pathlib import Path


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--rom", type=Path, required=True)
    p.add_argument("--decomp", type=Path, required=True)
    p.add_argument("--write-fixture", type=Path)
    args = p.parse_args()
    rom = args.rom.read_bytes()
    assert hashlib.sha1(rom).hexdigest() == "41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc"
    constants = {}
    for file in (args.decomp / "include/constants").glob("*.h"):
        for name, value in re.findall(r"^#define\s+(\w+)\s+(0x[0-9a-fA-F]+|\d+)\b", file.read_text(), re.M):
            constants[name] = int(value, 0)
    objects = json.loads((args.decomp / "data/maps/PalletTown/map.json").read_text())["object_events"]
    def number(value):
        return constants[value] if value in constants else int(str(value), 0)
    masks = []
    for i, obj in enumerate(objects):
        assert obj["type"] == "object"
        raw = struct.pack("<BBBBhhBBBBHHIH2x", i+1, number(obj["graphics_id"]),0,0,
                          obj["x"],obj["y"],obj["elevation"],number(obj["movement_type"]),
                          obj["movement_range_x"] | obj["movement_range_y"] << 4,0,
                          number(obj["trainer_type"]),number(obj["trainer_sight_or_berry_tree_id"]),
                          0,number(obj["flag"]))
        assert len(raw) == 24
        masks.append(raw)
    matches = []
    offset = rom.find(masks[0][:16])
    while offset >= 0:
        if offset % 4 == 0:
            records = [rom[offset+i*24:offset+(i+1)*24] for i in range(len(objects))]
            if all(len(raw)==24 and raw[:16]==mask[:16] and raw[20:]==mask[20:]
                   and (struct.unpack_from("<I",raw,16)[0]==0 if obj["script"]=="0x0"
                        else 0x08000000 <= struct.unpack_from("<I",raw,16)[0] < 0x09000000)
                   for raw, mask, obj in zip(records,masks,objects)):
                matches.append(offset)
        offset = rom.find(masks[0][:16],offset+1)
    assert len(matches)==1, matches
    offset = matches[0]
    data=rom[offset:offset+len(objects)*24]
    print(f"Pallet Town: {len(objects)} full 24-byte templates at 0x{offset+0x08000000:08X}")
    print(f"fixture SHA256 {hashlib.sha256(data).hexdigest()}")
    if args.write_fixture:
        args.write_fixture.parent.mkdir(parents=True,exist_ok=True)
        args.write_fixture.write_bytes(data)


if __name__ == "__main__":
    main()
