#!/usr/bin/env python3
"""Read-only BPRE v1.0 capture arithmetic probe; requires Python unicorn.

Runs the retail unsigned division routine and the Master Ball shake-loop
slice. This is an arithmetic/control-flow oracle, not a full gameplay replay.
Usage: python verify_capture_rng_rom.py /path/to/rom.gba
"""
import hashlib
import json
import struct
import sys
from pathlib import Path

from unicorn import Uc, UC_ARCH_ARM, UC_MODE_THUMB, UC_HOOK_CODE
from unicorn.arm_const import (
    UC_ARM_REG_R0, UC_ARM_REG_R1, UC_ARM_REG_R4, UC_ARM_REG_R6,
    UC_ARM_REG_SP, UC_ARM_REG_LR, UC_ARM_REG_PC,
)

rom = Path(sys.argv[1]).read_bytes()
sha1 = hashlib.sha1(rom).hexdigest()
assert sha1 == "41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc", "BPRE v1.0 required"
assert rom[0x250892:0x250896] == bytes([20, 15, 10, 15])
assert rom[0x250891] == 0, "retail Master Ball multiplier"


def machine():
    cpu = Uc(UC_ARCH_ARM, UC_MODE_THUMB)
    cpu.mem_map(0x08000000, 0x1000000)
    cpu.mem_write(0x08000000, rom)
    cpu.mem_map(0x02000000, 0x40000)
    cpu.mem_map(0x03000000, 0x10000)
    cpu.reg_write(UC_ARM_REG_SP, 0x03008000)
    return cpu


quotients = []
for numerator in (16711680, 1048560):
    cpu = machine()
    cpu.reg_write(UC_ARM_REG_LR, 0x08000001)
    cpu.reg_write(UC_ARM_REG_R0, numerator)
    cpu.reg_write(UC_ARM_REG_R1, 0)
    cpu.emu_start(0x081E4019, 0x08000000, count=10000)
    assert cpu.reg_read(UC_ARM_REG_PC) == 0x08000000
    quotient = cpu.reg_read(UC_ARM_REG_R0)
    assert quotient == 0
    quotients.append({"numerator": numerator, "denominator": 0, "quotient": quotient})

# These zero quotients, with Sqrt(0)==0, give the retail threshold of0.
# Execute the actual Random() call and comparison, then the Master Ball override.
cpu = machine()
cpu.reg_write(UC_ARM_REG_R0, 0)
cpu.reg_write(UC_ARM_REG_R4, 0)
cpu.reg_write(UC_ARM_REG_R6, 0)
last_item = struct.unpack_from("<I", rom, 0x2D7B8)[0]
assert last_item == 0x02023D68
cpu.mem_write(last_item, struct.pack("<H", 1))
calls = []


def on_code(_cpu, address, _size, _data):
    if address == 0x08044EC8:
        calls.append(address)


cpu.hook_add(UC_HOOK_CODE, on_code)
cpu.emu_start(0x0802D751, 0x0802D76C, count=10000)
assert cpu.reg_read(UC_ARM_REG_PC) == 0x0802D76C
assert len(calls) == 1
assert cpu.reg_read(UC_ARM_REG_R4) == 4
print(json.dumps({"rom_sha1": sha1, "unsigned_zero_division": quotients,
                  "master_ball_multiplier": 0, "master_ball_random_calls": len(calls),
                  "master_ball_result": 4}, indent=2))
