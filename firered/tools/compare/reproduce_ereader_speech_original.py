#!/usr/bin/env python3
"""Run original visiting-trainer Easy Chat formatting over all u16 word IDs.

Dictionary lookups use the independently captured original-C 65536-ID replay;
the formatter, fit predicate, word length, copy and assembly execute original C.
"""
import argparse
import gzip
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]


def function(source, name):
    match = re.search(r"^(?:static )?(?:void|bool8|u16|u8 \*)\s*" + re.escape(name) + r"\([^\n]*\)\s*\{", source, re.M)
    if not match:
        raise ValueError(name)
    begin = source.index("{", match.start())
    depth = 0
    for pos in range(begin, len(source)):
        depth += (source[pos] == "{") - (source[pos] == "}")
        if not depth:
            return source[match.start():pos + 1]
    raise ValueError(name)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reference", type=Path)
    parser.add_argument("--output", type=Path, default=ROOT / "assets/ereader_speech_native")
    parser.add_argument("--dictionary", type=Path, default=ROOT.parent / "assets/recreation-mailbox/drafts/easy-chat-native/inputs-001/original-c-word-replay.bin")
    args = parser.parse_args()
    source_paths = [args.reference / "src/easy_chat.c", args.reference / "src/battle_tower.c"]
    names = ["CopyEasyChatWord", "ConvertEasyChatWordsToString", "GetEasyChatWordStringLength", "EC_DoesEasyChatStringFitOnLine", "BufferBattleTowerTrainerMessage"]
    bodies = [function(path.read_text(), name) for name in names for path in [source_paths[1] if name == names[-1] else source_paths[0]]]
    harness = r'''
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
typedef uint8_t u8; typedef uint16_t u16; typedef int32_t s32; typedef u8 bool8;
#define TRUE 1
#define FALSE 0
#define EOS 255
#define CHAR_SPACE 0
#define CHAR_NEWLINE 254
#define CHAR_PROMPT_SCROLL 250
#define EC_WORD_UNDEFINED 65535
#define EC_GROUP(word) ((word)>>9)
#define EC_INDEX(word) ((word)&511)
static u8 dictionary[65536][68];
const u8 gText_ThreeQuestionMarks[]={0xac,0xac,0xac,EOS};
u8 gStringVar4[256];
bool8 IsECWordInvalid(u16 word) {return dictionary[word][2];}
const u8 *GetEasyChatWord(u8 group,u16 index) {return &dictionary[((u16)group<<9)|index][3];}
u16 StringLength(const u8 *s) {u16 n=0;while(s[n]!=EOS)++n;return n;}
u8 *StringCopy(u8 *dest,const u8 *src) {while(*src!=EOS)*dest++=*src++;*dest=EOS;return dest;}
'''
    harness += "\n\n".join(bodies)
    harness += r'''
void byte(unsigned v) {putchar(v&255);}
void word(unsigned v) {byte(v);byte(v>>8);}
void record(const u16 *words) {
    BufferBattleTowerTrainerMessage(words);
    for(unsigned i=0;i<6;++i)word(words[i]);
    byte(EC_DoesEasyChatStringFitOnLine(words,3,2,18));
    unsigned length=StringLength(gStringVar4)+1;word(length);
    fwrite(gStringVar4,1,length,stdout);
}
int main(int argc,char **argv) {
    if(argc!=2)return 2;
    FILE *file=fopen(argv[1],"rb");if(!file)return 3;
    if(fread(dictionary,1,sizeof(dictionary),file)!=sizeof(dictionary)||fgetc(file)!=EOF)return 4;
    fclose(file);
    for(unsigned id=0;id<65536;++id)if((dictionary[id][0]|dictionary[id][1]<<8)!=id)return 5;
    fwrite("ETM1",1,4,stdout);unsigned count=2*6*65536+8192;word(count);word(count>>16);
    u16 phrase[6];
    for(unsigned base=0;base<2;++base)for(unsigned position=0;position<6;++position)
    for(unsigned id=0;id<65536;++id) {
        for(unsigned i=0;i<6;++i)phrase[i]=base?0xffff:0x142f;
        phrase[position]=id;record(phrase);
    }
    uint32_t seed=0x20261022;
    for(unsigned n=0;n<8192;++n) {
        for(unsigned i=0;i<6;++i){seed=seed*1664525+1013904223;phrase[i]=seed>>16;}
        record(phrase);
    }
    return ferror(stdout);
}
'''
    with tempfile.TemporaryDirectory() as directory:
        c = Path(directory) / "oracle.c"
        binary = Path(directory) / "oracle"
        c.write_text(harness)
        subprocess.run(["cc", "-std=c11", "-O2", str(c), "-o", str(binary)], check=True)
        raw = subprocess.check_output([str(binary), str(args.dictionary)])
    assert raw[:4] == b"ETM1" and int.from_bytes(raw[4:8], "little") == 794624
    compressed = gzip.compress(raw, mtime=0)
    args.output.mkdir(parents=True, exist_ok=True)
    (args.output / "cases.bin.gz").write_bytes(compressed)
    sha = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
    provenance = {
        "reference_commit": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=args.reference, text=True).strip(),
        "sources": {str(path.relative_to(args.reference)): sha(path) for path in source_paths},
        "functions": {name: hashlib.sha256(body.encode()).hexdigest() for name, body in zip(names, bodies)},
        "dictionary_original_c_sha256": sha(args.dictionary),
        "cases": 794624, "raw_bytes": len(raw), "compressed_bytes": len(compressed),
        "raw_sha256": hashlib.sha256(raw).hexdigest(), "compressed_sha256": hashlib.sha256(compressed).hexdigest(),
        "scope": "Original raw Easy Chat message formatting, byte length, undefined/invalid words, separators, 18-byte threshold and PROMPT_SCROLL; all u16 IDs in all six positions under two base phrases plus 8192 mixed phrases. Not battle or field printer timing.",
    }
    (args.output / "provenance.json").write_text(json.dumps(provenance, indent=2) + "\n")
    print(json.dumps(provenance))


if __name__ == "__main__":
    main()
