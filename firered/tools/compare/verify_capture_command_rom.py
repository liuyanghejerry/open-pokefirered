#!/usr/bin/env python3
"""Execute the complete BPRE 1.0 Cmd_handleballthrow from the user's ROM.

Prepared command-boundary inputs only. This does not run a battle/controller
movie. Random, both division routines, controller packet publication, exec
marking, SetMonData and party counting execute as real ARM/Thumb instructions.
Declared external leaves: current map type, caught-Dex lookup, BIOS Sqrt.
"""
import hashlib
import json
import math
import struct
from pathlib import Path

from unicorn import Uc, UC_ARCH_ARM, UC_MODE_THUMB, UC_HOOK_CODE, UC_HOOK_INTR
from unicorn.arm_const import *

BASE = 0x08000000
ENTRY = 0x0802D434
STOP = BASE
LITERALS = dict(exec=0x2D474, active=0x2D478, attacker=0x2D47C,
                target=0x2D480, flags=0x2D484, script_ptr=0x2D488,
                ghost_script=0x2D48C, trainer_script=0x2D4B0,
                tutorial_script=0x2D4D8, last_item=0x2D500,
                battle_struct_ptr=0x2D504, species_info=0x2D53C,
                battle_mons=0x2D540, results=0x2D61C,
                ball_bonuses=0x2D694, party_indexes=0x2D710,
                enemy_party=0x2D718, success_script=0x2D70C,
                comm=0x2D7F4, shake_script=0x2D7FC,
                player_party=0x40C7C, rng=0x44EDC, transfer=0xE1B0,
                buffer_a=0xD908)


def mon(species):
    """Valid prepared BoxPokemon, personality/OTID zero (GAEM order)."""
    data = bytearray(100)
    data[8:18] = bytes([255]) * 10
    data[18:20] = bytes([2, 2])  # English, hasSpecies
    data[20:27] = bytes([255]) * 7
    struct.pack_into('<H', data, 32, species)
    data[41] = 70  # native growth.friendship
    struct.pack_into('<H', data, 28, sum(struct.unpack_from('<24H', data, 32)) & 65535)
    return bytes(data)


class Oracle:
    def __init__(self, rom_path):
        self.rom = Path(rom_path).read_bytes()
        assert hashlib.sha1(self.rom).hexdigest() == '41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc'
        self.addr = {key: struct.unpack_from('<I', self.rom, offset)[0]
                     for key, offset in LITERALS.items()}
        assert self.addr['ball_bonuses'] == 0x08250892
        assert self.rom[0x250891:0x250896] == bytes([0, 20, 15, 10, 15])
        self.cpu = Uc(UC_ARCH_ARM, UC_MODE_THUMB)
        self.cpu.mem_map(BASE, 0x1000000)
        self.cpu.mem_write(BASE, self.rom)
        self.cpu.mem_map(0x02000000, 0x40000)
        self.cpu.mem_map(0x03000000, 0x10000)
        self.cpu.reg_write(UC_ARM_REG_SP, 0x03007F00)
        self.cpu.reg_write(UC_ARM_REG_LR, STOP | 1)
        self.context = self.cpu.context_save()
        self.cpu.hook_add(UC_HOOK_CODE, self.command_hook,
                          begin=ENTRY, end=0x0802D7F2)
        for addr in [0x08056188, 0x08088E74, 0x08044EC8, 0x0800E194,
                     0x08017248, 0x0804037C, 0x08040C3C]:
            self.cpu.hook_add(UC_HOOK_CODE, self.leaf_hook, begin=addr, end=addr)
        self.cpu.hook_add(UC_HOOK_INTR, self.interrupt)

    def read(self, addr, size):
        return int.from_bytes(self.cpu.mem_read(addr, size), 'little')

    def write(self, addr, value, size):
        self.cpu.mem_write(addr, value.to_bytes(size, 'little'))

    def command_hook(self, cpu, address, size, _):
        if address == 0x0802D62A:
            self.catch_rate = cpu.reg_read(UC_ARM_REG_R5)
            self.multiplier = cpu.reg_read(UC_ARM_REG_R4)
        elif address == 0x0802D6BC:
            self.odds = cpu.reg_read(UC_ARM_REG_R6)
        elif address == 0x0802D744:
            self.threshold = cpu.reg_read(UC_ARM_REG_R6)
        elif address in (0x0802D6F6, 0x0802D7A6):
            self.events.append(['party_count_return', cpu.reg_read(UC_ARM_REG_R0)])

    def leaf_hook(self, cpu, address, size, _):
        r0, r1, r2 = [cpu.reg_read(r) for r in (UC_ARM_REG_R0, UC_ARM_REG_R1, UC_ARM_REG_R2)]
        if address in (0x08056188, 0x08088E74):
            value = self.case['map_type'] if address == 0x08056188 else int(self.case['caught'])
            self.events.append(['map_type' if address == 0x08056188 else 'caught_dex', value])
            cpu.reg_write(UC_ARM_REG_R0, value)
            cpu.reg_write(UC_ARM_REG_PC, cpu.reg_read(UC_ARM_REG_LR))
        elif address == 0x08044EC8:
            self.events.append(['random', self.read(self.addr['rng'], 4)])
        elif address == 0x0800E194:
            self.events.append(['emit_ball', r0, r1])
        elif address == 0x08017248:
            self.events.append(['mark_exec', r0])
        elif address == 0x0804037C:
            assert r1 == 38, ('only POKEBALL may be written', r1)
            self.events.append(['set_ball', r0, r1, self.read(r2, 2)])
        elif address == 0x08040C3C:
            self.events.append(['party_count'])

    def interrupt(self, cpu, number, _):
        pc = cpu.reg_read(UC_ARM_REG_PC)
        instruction = self.read(pc - 2, 2)
        assert number == 2 and instruction == 0xDF08, (number, hex(pc), hex(instruction))
        value = cpu.reg_read(UC_ARM_REG_R0)
        self.events.append(['bios_sqrt', value])
        cpu.reg_write(UC_ARM_REG_R0, math.isqrt(value))

    def run(self, **overrides):
        case = dict(item=4, species=25, hp=10, max_hp=30, status=0,
                    level=15, types=[13, 13], safari_factor=3, turn=0,
                    map_type=0, caught=False, party_count=3, party_index=0,
                    attacker=0, flags=0, exec=0, attempts=0, seed=0x12345678)
        case.update(overrides)
        assert 1 <= case['item'] <= 12
        assert 0 < case['max_hp'] <= 65535 and 0 <= case['hp'] <= case['max_hp']
        assert case['attacker'] in (0, 1, 2, 3) and 0 <= case['party_index'] < 6
        assert not case['flags'] & 2, 'link is outside this command admission'
        self.case, self.events, self.odds, self.threshold = case, [], None, None
        self.catch_rate = self.multiplier = None
        cpu, a = self.cpu, self.addr
        cpu.context_restore(self.context)
        cpu.mem_write(0x02000000, bytes(0x40000))
        cpu.mem_write(0x03000000, bytes(0x10000))
        for name, value, size in [('exec', case['exec'], 4), ('attacker', case['attacker'], 1),
                                  ('active', 3, 1), ('target', 2, 1), ('flags', case['flags'], 4),
                                  ('last_item', case['item'], 2), ('rng', case['seed'], 4),
                                  ('script_ptr', 0x081D9A3F, 4),
                                  ('battle_struct_ptr', 0x0203E000, 4)]:
            self.write(a[name], value, size)
        self.write(0x0203E07C, case['safari_factor'], 1)
        target = case['attacker'] ^ 1
        self.write(a['party_indexes'] + 2 * target, case['party_index'], 2)
        battle_mon = a['battle_mons'] + 88 * target
        for offset, value, size in [(0, case['species'], 2), (0x28, case['hp'], 2),
                                    (0x2C, case['max_hp'], 2), (0x2A, case['level'], 1),
                                    (0x21, case['types'][0], 1), (0x22, case['types'][1], 1),
                                    (0x4C, case['status'], 4)]:
            self.write(battle_mon + offset, value, size)
        self.write(a['results'] + 0x13, case['turn'], 1)
        cpu.mem_write(a['results'] + 0x36, bytes([case['attempts']]) * 11)
        cpu.mem_write(a['comm'], bytes([0xA5]) * 8)
        cpu.mem_write(a['buffer_a'], bytes([0xA5]) * 2048)
        for i in range(6):
            cpu.mem_write(a['player_party'] + 100 * i, mon(25 if i < case['party_count'] else 0))
            cpu.mem_write(a['enemy_party'] + 100 * i, mon([1, 4, 7, 25, 133, 150][i]))
        before_party = bytes(cpu.mem_read(a['enemy_party'], 600))
        cpu.emu_start(ENTRY | 1, STOP, count=200000)
        assert cpu.reg_read(UC_ARM_REG_PC) == STOP, hex(cpu.reg_read(UC_ARM_REG_PC))
        after_party = bytes(cpu.mem_read(a['enemy_party'], 600))
        changed_slots = [i for i in range(6) if before_party[i*100:(i+1)*100] != after_party[i*100:(i+1)*100]]
        changed_bytes = [i for i in range(600) if before_party[i] != after_party[i]]
        ball_values = [(struct.unpack_from('<H', after_party, i*100+70)[0] >> 11) & 15
                       for i in range(6)]
        for i in changed_bytes:
            assert i // 100 == case['party_index'] and i % 100 in (28, 29, 70, 71)
        return dict(input=case, odds=self.odds, threshold=self.threshold,
                    catch_rate=self.catch_rate, multiplier=self.multiplier,
                    events=self.events, script=self.read(a['script_ptr'], 4),
                    active=self.read(a['active'], 1), target=self.read(a['target'], 1),
                    exec=self.read(a['exec'], 4), chooser=self.read(a['comm'] + 5, 1),
                    seed=self.read(a['rng'], 4),
                    attempts=list(cpu.mem_read(a['results'] + 0x36, 11)),
                    used_master=bool(self.read(a['results'] + 5, 1) & 2),
                    packet=list(cpu.mem_read(a['transfer'], 2)),
                    buffer_a=[list(cpu.mem_read(a['buffer_a'] + 512*i, 2))
                              for i in range(4)],
                    enemy_changed_slots=changed_slots,
                    enemy_ball_values=ball_values,
                    enemy_before_sha256=hashlib.sha256(before_party).hexdigest(),
                    enemy_after_sha256=hashlib.sha256(after_party).hexdigest())


def cases():
    for item in range(1, 13):
        for seed in (0, 0x12345678, 0xFFFFFFFF):
            yield f'ball.{item}.seed.{seed}', dict(item=item, seed=seed)
    for flags in (8, 0x8000, 0x200, 0x10000, 0x8008, 0x8200, 0x10008, 0x18208):
        for item in (1, 4, 5):
            for attacker in (0, 2):
                yield f'precedence.{flags}.{item}.{attacker}', dict(flags=flags, item=item, attacker=attacker)
    for mask in (1, 2, 4, 8, 16, 0x100, 0xFFFFFFFF):
        for flags in (0, 8, 0x8000):
            for attacker in range(4):
                yield f'busy.{mask}.{flags}.{attacker}', dict(exec=mask, flags=flags, attacker=attacker)
    for first in (6, 11, 13):
        for second in (0, 6, 11, 13):
            yield f'net.{first}.{second}', dict(item=6, types=[first, second])
    for map_type in (0, 1, 5):
        yield f'dive.{map_type}', dict(item=7, map_type=map_type)
    for level in (1, 29, 30, 31, 39, 40, 100, 255):
        yield f'nest.{level}', dict(item=8, level=level)
    for caught in (False, True):
        yield f'repeat.{int(caught)}', dict(item=9, caught=caught)
    for turn in range(256):
        yield f'timer.{turn}', dict(item=10, turn=turn)
    for factor in range(256):
        yield f'safari_factor.{factor}', dict(item=5, safari_factor=factor)
    for species in (0, 129, 150):
        for item in (4, 5):
            for status in (0, 1, 7, 32, 8, 16, 64, 128, 9):
                for hp in (1, 30):
                    yield f'status.{species}.{item}.{status}.{hp}', dict(species=species, item=item, status=status, hp=hp)
    for hp in (99, 100):
        for count in (0, 5, 6):
            for seed in (0, 0x12345678, 0xFFFFFFFF):
                yield f'odds_boundary.{hp}.{count}.{seed}', dict(item=3, species=129, max_hp=200, hp=hp, party_count=count, seed=seed)
    for index in range(6):
        for attacker in range(4):
            for count in (0, 5, 6):
                yield f'physical_delivery.{index}.{attacker}.{count}', dict(item=1, party_index=index, attacker=attacker, party_count=count)
    for item in (2, 3, 4, 6, 7, 8, 9, 10, 11, 12):
        for attempts in (0, 254, 255):
            yield f'attempts.{item}.{attempts}', dict(item=item, attempts=attempts)
    for seed in range(128):
        yield f'shakes.{seed}', dict(seed=seed)


def main():
    import argparse
    from collections import Counter
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('rom', type=Path)
    outputs = parser.add_mutually_exclusive_group(required=True)
    outputs.add_argument('--output', type=Path, help='write observed command fixtures')
    outputs.add_argument('--check', type=Path, help='reexecute and compare every frozen fixture')
    args = parser.parse_args()
    oracle = Oracle(args.rom)
    rows = []
    if args.check:
        expected = json.loads(args.check.read_text())
        for frozen in expected['cases']:
            actual = dict(label=frozen['label'], **oracle.run(**frozen['input']))
            assert actual == frozen, f"ROM command divergence: {frozen['label']}"
            rows.append(actual)
    else:
        rows = [dict(label=name, **oracle.run(**inputs)) for name, inputs in cases()]
    results = Counter(row['packet'][1] for row in rows if row['events'])
    assert set(results) == set(range(7)), results
    for row in rows:
        if row['input']['exec']:
            assert not row['events'] and not row['enemy_changed_slots']
            assert (row['active'], row['target'], row['exec'], row['chooser']) == (3, 2, row['input']['exec'], 0xA5)
            assert row['buffer_a'] == [[0xA5, 0xA5]] * 4
        else:
            actor = row['input']['attacker']
            assert (row['active'], row['target'], row['exec']) == (actor, actor ^ 1, 1 << actor)
            assert row['packet'][0] == 13
            assert row['buffer_a'] == [row['packet'] if i == actor else [0xA5, 0xA5]
                                       for i in range(4)]
    document = dict(version=1, rom_sha1=hashlib.sha1(oracle.rom).hexdigest(),
                    rom_sha256=hashlib.sha256(oracle.rom).hexdigest(),
                    command_address=ENTRY, literals=oracle.addr,
                    scope='Complete Cmd_handleballthrow ARM execution with prepared command-boundary inputs. Map type/Dex caught are declared query leaves; BIOS Sqrt uses integer floor. Native Random/division/packet/exec/SetMonData/party count execute in ROM. No controller/movie, prefix text, natural battle, whole VM or pixel equivalence claim.',
                    cases=rows)
    if args.output:
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(json.dumps(document, indent=2) + '\n')
    print(json.dumps(dict(status='passed', cases=len(rows), native_cases=dict(results),
                          rom_sha256=document['rom_sha256'], checked=bool(args.check))))


if __name__ == '__main__':
    main()
