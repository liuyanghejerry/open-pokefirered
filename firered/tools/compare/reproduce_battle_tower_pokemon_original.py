#!/usr/bin/env python3
"""Execute original CreateBattleTowerMon with recorded engine primitives.

This proves raw record layout, bitfields and the ordered native calls. It does
not replace testing CreateMon/stat calculation or the battle callback itself.
"""
import argparse
import gzip
import hashlib
import json
from pathlib import Path
import random
import re
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]


def body(source, pattern):
    match = re.search(pattern, source, re.M)
    if not match:
        raise ValueError(pattern)
    begin = source.index("{", match.start())
    depth = 0
    for pos in range(begin, len(source)):
        depth += (source[pos] == "{") - (source[pos] == "}")
        if not depth:
            return source[match.start():pos + 1]
    raise ValueError(pattern)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reference", type=Path)
    parser.add_argument("--output", type=Path, default=ROOT / "assets/battle_tower_pokemon_native")
    args = parser.parse_args()
    source = (args.reference / "src/pokemon.c").read_text()
    header = (args.reference / "include/pokemon.h").read_text()
    function = body(source, r"^void CreateBattleTowerMon\([^\n]*\)\s*\{")
    record = body(header, r"^struct BattleTowerPokemon\s*\{") + ";"
    harness = r'''
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stddef.h>
#include "constants/pokemon.h"
typedef uint8_t u8; typedef uint16_t u16; typedef uint32_t u32; typedef int32_t s32;
#define TRUE 1
#define MAX_MON_MOVES 4
#define POKEMON_NAME_LENGTH 10
struct Pokemon {u8 unused;};
'''
    harness += record + r'''
_Static_assert(sizeof(struct BattleTowerPokemon)==44,"native slot size");
_Static_assert(offsetof(struct BattleTowerPokemon,moves)==4,"moves");
_Static_assert(offsetof(struct BattleTowerPokemon,level)==12,"level");
_Static_assert(offsetof(struct BattleTowerPokemon,otId)==20,"OT");
_Static_assert(offsetof(struct BattleTowerPokemon,personality)==28,"personality");
_Static_assert(offsetof(struct BattleTowerPokemon,nickname)==32,"nickname");
_Static_assert(offsetof(struct BattleTowerPokemon,friendship)==43,"friendship");
static u8 trace[128];static unsigned at;
void byte(unsigned value) {if(at>=sizeof(trace))abort();trace[at++]=value;}
void half(unsigned value) {byte(value);byte(value>>8);}
void word(u32 value) {half(value);half(value>>16);}
void CreateMon(struct Pokemon *m,u16 species,u8 level,u8 fixedIV,u8 fixedPersonality,u32 personality,u8 otType,u32 otId) {
    (void)m;byte(0);half(species);byte(level);byte(fixedIV);byte(fixedPersonality);word(personality);byte(otType);word(otId);
}
void SetMonMoveSlot(struct Pokemon *m,u16 move,u8 slot) {(void)m;byte(1);byte(slot);half(move);}
void SetMonData(struct Pokemon *m,unsigned field,const void *raw) {
    (void)m;const u8 *p=raw;
    if(field==MON_DATA_HELD_ITEM) {byte(3);byte(p[0]);byte(p[1]);}
    else if(field==MON_DATA_NICKNAME) {
        // Actual SetBoxMonData copies exactly POKEMON_NAME_LENGTH bytes,
        // including stale bytes after EOS; it ignores saved nickname[10].
        byte(4);for(unsigned i=0;i<POKEMON_NAME_LENGTH;++i)byte(p[i]);
    } else {byte(2);byte(field);byte(*p);}
}
void CalculateMonStats(struct Pokemon *m) {(void)m;byte(5);}
'''
    harness += function + r'''
int main(void) {
    struct BattleTowerPokemon src;struct Pokemon mon;
    while(fread(&src,1,sizeof(src),stdin)==sizeof(src)) {
        at=0;CreateBattleTowerMon(&mon,&src);if(at!=91)return 2;
        fwrite(&src,1,sizeof(src),stdout);fwrite(trace,1,at,stdout);
    }
    return ferror(stdin)||ferror(stdout);
}
'''
    pattern = bytes((i * 73 + 19) & 255 for i in range(44))
    japanese = bytearray(pattern)
    japanese[32:43] = bytes([0xfc, 0x15, 0xbb, 0xff, 0xbc, 0, 0xfd, 0xfe, 0xfa, 0x16, 0x7e])
    records = [bytes(44), bytes([255]) * 44, pattern, bytes(japanese)]
    for base in (0, 255):
        for bit in range(44 * 8):
            raw = bytearray([base] * 44)
            raw[bit // 8] ^= 1 << (bit % 8)
            records.append(bytes(raw))
    for position in range(44):
        for value in range(256):
            raw = bytearray(pattern)
            raw[position] = value
            records.append(bytes(raw))
    rng = random.Random(20261022)
    records += [bytes(rng.randrange(256) for _ in range(44)) for _ in range(4096)]
    assert len(records) == 16068
    with tempfile.TemporaryDirectory() as directory:
        c = Path(directory) / "oracle.c"
        binary = Path(directory) / "oracle"
        c.write_text(harness)
        subprocess.run(["cc", "-std=c11", "-O2", "-I", str(args.reference / "include"), str(c), "-o", str(binary)], check=True)
        result = subprocess.run([str(binary)], input=b"".join(records), capture_output=True, check=True).stdout
    assert len(result) == len(records) * (44 + 91)
    raw = b"BTP1" + len(records).to_bytes(4, "little") + result
    compressed = gzip.compress(raw, mtime=0)
    args.output.mkdir(parents=True, exist_ok=True)
    (args.output / "cases.bin.gz").write_bytes(compressed)
    sha = lambda value: hashlib.sha256(value).hexdigest()
    provenance = {
        "reference_commit": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=args.reference, text=True).strip(),
        "sources": {name: sha((args.reference / name).read_bytes()) for name in ("src/pokemon.c", "include/pokemon.h", "include/constants/pokemon.h")},
        "function_sha256": sha(function.encode()), "record_struct_sha256": sha(record.encode()),
        "records": len(records), "primitive_calls_per_record": 23, "trace_bytes_per_record": 91,
        "raw_bytes": len(raw), "compressed_bytes": len(compressed),
        "raw_sha256": sha(raw), "compressed_sha256": sha(compressed),
        "scope": "Original CreateBattleTowerMon with verbatim struct, checked native offsets, all byte values at every position, all single-bit flips under zero/FF and random records. Captures CreateMon args, move writes, all field writes and final CalculateMonStats order; not engine primitive implementations, RNG/stat values or battle callback.",
    }
    (args.output / "provenance.json").write_text(json.dumps(provenance, indent=2) + "\n")
    print(json.dumps(provenance))


if __name__ == "__main__":
    main()
