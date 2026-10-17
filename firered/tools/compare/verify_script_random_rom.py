#!/usr/bin/env python3
"""Original BPRE ScrCmd_random controlled CPU oracle; no field/VBlank scheduler.

ROM is read only. Execute the original bytecode reader, VarGet, Random and
unsigned remainder helper. No ROM instructions are patched. Unicorn required.
"""
import argparse
import csv
import hashlib
import io
import json
from pathlib import Path
import struct
from unicorn import Uc, UC_ARCH_ARM, UC_MODE_THUMB, UC_HOOK_CODE
from unicorn.arm_const import UC_ARM_REG_R0, UC_ARM_REG_SP, UC_ARM_REG_LR, UC_ARM_REG_PC

ROM_SHA1 = '41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc'
COMMAND = 0x0806A5DC
VAR_POINTER = 0x0806E454
RANDOM = 0x08044EC8
CONTEXT = 0x0203F000
BYTECODE = 0x0203F100
RESULT = 0x020370D0
RNG = 0x03005000


def sample(rom):
    cpu = Uc(UC_ARCH_ARM, UC_MODE_THUMB)
    for address, size in [(0x08000000, 0x1000000), (0x02000000, 0x40000),
                          (0x03000000, 0x10000), (0x04000000, 0x1000)]:
        cpu.mem_map(address, size)
    cpu.mem_write(0x08000000, rom)
    cpu.mem_write(0x03005008, struct.pack('<I', 0x02014000))
    draws = [0]

    def hook(_cpu, address, _size, _data):
        if address == RANDOM:
            draws[0] += 1

    cpu.hook_add(UC_HOOK_CODE, hook)

    def call(address, r0):
        cpu.reg_write(UC_ARM_REG_R0, r0)
        cpu.reg_write(UC_ARM_REG_SP, 0x03007D00)
        cpu.reg_write(UC_ARM_REG_LR, 0x08000001)
        cpu.emu_start(address | 1, 0x08000000, count=10000)
        assert cpu.reg_read(UC_ARM_REG_PC) == 0x08000000
        return cpu.reg_read(UC_ARM_REG_R0)

    inverse = pow(0x41C64E6D, -1, 1 << 32)
    seeds = [0, 1, 0x1234, 0xFFFFFFFF]
    seeds += [(((value << 16) - 0x6073) * inverse) & 0xFFFFFFFF
              for value in list(range(16)) + [65534, 65535]]
    inputs = [(n, n) for n in (0, 1, 3, 4, 255, 256, 16383)]
    inputs += [(argument, n) for argument in (0x4000, 0x8004)
               for n in (0, 1, 3, 4, 65535)]
    inputs += [(0x800D, n) for n in (3, 4, 65535)]
    out = io.StringIO()
    writer = csv.writer(out, lineterminator='\n')
    writer.writerow(['seed', 'argument', 'maximum', 'rng', 'result', 'draws', 'bytes_read', 'return_value'])
    for seed in seeds:
        for argument, maximum in inputs:
            cpu.mem_write(RESULT, struct.pack('<H', 0xA55A))
            if argument >= 0x4000:
                pointer = call(VAR_POINTER, argument)
                assert 0x02000000 <= pointer < 0x02040000
                cpu.mem_write(pointer, struct.pack('<H', maximum))
            cpu.mem_write(CONTEXT + 8, struct.pack('<I', BYTECODE))
            cpu.mem_write(BYTECODE, struct.pack('<H', argument))
            cpu.mem_write(RNG, struct.pack('<I', seed))
            draws[0] = 0
            returned = call(COMMAND, CONTEXT)
            state = struct.unpack('<I', cpu.mem_read(RNG, 4))[0]
            result = struct.unpack('<H', cpu.mem_read(RESULT, 2))[0]
            advance = struct.unpack('<I', cpu.mem_read(CONTEXT + 8, 4))[0] - BYTECODE
            assert state == (seed * 0x41C64E6D + 0x6073) & 0xFFFFFFFF
            assert result == ((state >> 16) % maximum if maximum else 0)
            assert (draws[0], advance, returned) == (1, 2, 0)
            writer.writerow([seed, argument, maximum, state, result, draws[0], advance, returned])
    return out.getvalue().encode()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--rom', required=True, type=Path)
    parser.add_argument('--output', required=True, type=Path)
    args = parser.parse_args()
    rom = args.rom.read_bytes()
    assert hashlib.sha1(rom).hexdigest() == ROM_SHA1
    # Pin the command body and its result pointer; reject a different ROM.
    assert struct.unpack_from('<I', rom, 0x6A60C)[0] == RESULT
    trace = sample(rom)
    assert trace == sample(rom), 'complete original CPU matrix must repeat byte-identically'
    repo = Path(__file__).resolve().parents[2]
    fixture = repo / 'docs/regression-script-random-rom/trace.csv'
    if fixture.exists():
        assert trace == fixture.read_bytes(), 'fixed fixture differs; never overwrite it'
    args.output.mkdir(parents=True, exist_ok=True)
    (args.output / 'trace.csv').write_bytes(trace)
    report = dict(rom_sha1=ROM_SHA1, rows=440, repeats_identically=True,
                  trace_sha256=hashlib.sha256(trace).hexdigest(),
                  source_sha256=hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
                  command=hex(COMMAND), random=hex(RANDOM), result=hex(RESULT),
                  scope=__doc__.strip())
    assert hashlib.sha1(args.rom.read_bytes()).hexdigest() == ROM_SHA1
    (args.output / 'verification.json').write_text(json.dumps(report, indent=2) + '\n')
    print(json.dumps(report))


if __name__ == '__main__':
    main()
