"""Compare every size-record hash with the pinned original C functions.

The C host supplies Magikarp/Heracross dex heights and ASCII string services.
Rust calls the actual data module with a minimal Mon type for its unused
comparison API. This checks size arithmetic and formatting, not script input,
RNG, rendering, or full-ROM execution. All binaries and traces are temporary.
"""

import argparse
from pathlib import Path
import re
import subprocess
import tempfile

from reproduce_forced_switch_original import PIN


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--reference', type=Path, required=True)
    args = parser.parse_args()
    source = subprocess.check_output([
        'git', '-C', str(args.reference), 'show', PIN + ':src/pokemon_size_record.c'
    ], text=True)
    table = re.search(r'^struct UnknownStruct\n\{.*?^\};\n\n'
                      r'static const struct UnknownStruct sBigMonSizeTable\[\] =\n\{.*?^\};',
                      source, re.M | re.S)
    assert table, 'original size table unavailable'
    functions = []
    for name in ['TranslateBigMonSizeTableIndex', 'GetMonSize', 'FormatMonSizeRecord']:
        body = re.search(r'^static (?:u8|u32|void) ' + name + r'\([^;]*?\)\n\{.*?^\}',
                         source, re.M | re.S)
        assert body, name
        functions.append(body[0])
    c_source = r'''
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;
typedef uint16_t u16;
typedef uint32_t u32;
typedef uint64_t u64;
#define UNITS_IMPERIAL
#define STR_CONV_MODE_LEFT_ALIGN 0
static const u8 gText_DecimalPoint[] = ".";
static u16 SpeciesToNationalPokedexNum(u16 height) { return height; }
static u32 GetPokedexHeightWeight(u16 height, int weight) {
    (void)weight; return height;
}
static u8 *ConvertIntToDecimalStringN(u8 *text, u32 n, int mode, int digits) {
    (void)mode; (void)digits;
    return text + sprintf((char *)text, "%u", n);
}
static u8 *StringAppend(u8 *text, const u8 *suffix) {
    strcat((char *)text, (const char *)suffix);
    return text + strlen((const char *)text);
}
''' + table[0] + '\n' + '\n\n'.join(functions) + r'''
int main(void) {
    const u16 heights[] = {9, 15};
    for (unsigned i = 0; i < 2; i++) {
        for (u32 hash = 0; hash <= UINT16_MAX; hash++) {
            u32 size = GetMonSize(heights[i], hash);
            u8 text[32] = {0};
            FormatMonSizeRecord(text, size);
            printf("%u,%u,%u,%u,%s\n", heights[i], hash,
                   TranslateBigMonSizeTableIndex(hash), size, text);
        }
    }
}
'''
    module = Path(__file__).resolve().parents[2] / 'crates/firered-data/src/size_record.rs'
    rust_source = r'''
#![allow(dead_code)]
mod pokedex {
    pub struct Mon {
        pub is_egg: bool, pub species: String,
        pub personality: u32, pub ivs: [u8; 6],
    }
}
''' + '#[path = ' + 'r#"' + str(module) + '"#]\nmod size_record;\n' + r'''
fn main() {
    for keeper in [size_record::MAGIKARP_KEEPER, size_record::HERACROSS_KEEPER] {
        for hash in 0..=u16::MAX {
            let size = size_record::mon_size_mm(keeper.height_dm, hash);
            println!("{},{},{},{},{}", keeper.height_dm, hash,
                     size_record::table_index(hash), size, size_record::format_size(size));
        }
    }
}
'''
    with tempfile.TemporaryDirectory(prefix='firered-size-record-') as directory:
        root = Path(directory)
        (root / 'original.c').write_text(c_source)
        (root / 'actual.rs').write_text(rust_source)
        subprocess.run(['cc', '-std=c11', '-O2', '-Wall', '-Wextra', '-Werror',
                        str(root / 'original.c'), '-o', str(root / 'original')], check=True)
        subprocess.run(['rustc', '--edition=2021', '-C', 'overflow-checks=yes',
                        str(root / 'actual.rs'), '-o', str(root / 'actual')], check=True)
        expected = subprocess.check_output([str(root / 'original')], text=True).splitlines()
        actual = subprocess.check_output([str(root / 'actual')], text=True).splitlines()
    assert len(expected) == len(actual) == 131072
    mismatches = [(want, got) for want, got in zip(expected, actual) if want != got]
    assert not mismatches, (f'{len(mismatches)} size-record mismatches; '
                            f'(height,hash,index,mm,inches), first pairs: {mismatches[:4]}')
    print('PASS: 131072 original size-record results; temporary binaries removed')


if __name__ == '__main__':
    main()
