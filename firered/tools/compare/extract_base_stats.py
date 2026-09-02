#!/usr/bin/env python3
"""extract_base_stats.py — 在 ROM 二进制中定位并逐字节验证 gBaseStats，
提取 baseFriendship（偏移 0x12）与 eggCycles（偏移 0x11）。

真值: firered/assets/pokedex.json（species 1..251 = 全国序 Kanto+Johto）
布局: struct SpeciesInfo stride 0x1C（参考库 include/pokemon.h:209），
槽位排布（ROM 实测）：0=NONE 全零；1..251 = 全国序；252..276 = 25 个
同一填充槽；277..411 = 丰缘段（非全国序，靠签名唯一匹配；Chimecho
在表尾 411，Deoxys 410）。纯属性物种的第二属性槽编码不统一
（Johto 段 = 0、丰缘段 = 重复第一属性），匹配时放宽。

用法: python3 tools/compare/extract_base_stats.py
产物: tools/compare/rom_truth/base_stats.json
退出码: 全表校验通过 0，否则 1。
"""

import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROM = Path("/Users/liuyanghe02/develop/open-pokefirered/assets/"
           "1636 - Pokemon Fire Red (U)(Squirrels).gba")
DEX = HERE.parent.parent / "assets" / "pokedex.json"
OUT = HERE / "rom_truth" / "base_stats.json"

STRIDE = 0x1C
FRIENDSHIP_OFF = 0x12
EGG_CYCLES_OFF = 0x11
JOHTO_END = 251          # 槽 1..251 = 全国序
HOENN_SPECIES_START = 252  # 我们数据的列表下标：丰缘物种从这里开始
HOENN_SLOT_START = 277   # ROM 槽 277..411 = 丰缘段
FILLER_START = 252       # ROM 槽 252..276 = 填充槽


def sig_stats_tail(sp):
    """6 基础种族值 + 捕获率 + 经验产出（结构偏移 0x00..0x05, 0x08, 0x09）。"""
    stats = bytes([sp["base_hp"], sp["base_atk"], sp["base_def"],
                   sp["base_speed"], sp["base_spatk"], sp["base_spdef"]])
    return stats, bytes([sp["catch_rate"], sp["exp_yield"]])


def sig_types(sp, dex):
    """两个属性槽（偏移 0x06..0x07）。"""
    tids = [dex["types"][t] for t in sp.get("types", [])]
    if tids and len(tids) < 2:
        tids.append(tids[0])
    return tids + [0] * (2 - len(tids))


def sig_matches(got, sp, dex):
    """前 10 字节匹配。第二属性槽放宽为 0/同属性（ROM 两段编码不一）。"""
    stats, tail = sig_stats_tail(sp)
    tids = sig_types(sp, dex)
    return (got[0:6] == stats and got[8:10] == tail
            and got[6] == tids[0] and got[7] in (tids[1], 0))


def extract(rom, base, slot, sp, dex, out):
    got = rom[base + slot * STRIDE: base + slot * STRIDE + 10]
    if not sig_matches(got, sp, dex):
        raise SystemExit(f"槽 {slot} 与 {sp['name']} 不符: {got.hex()}")
    e = rom[base + slot * STRIDE: base + (slot + 1) * STRIDE]
    out[sp["name"]] = {"friendship": e[FRIENDSHIP_OFF],
                       "egg_cycles": e[EGG_CYCLES_OFF],
                       "rom_slot": slot}


def main():
    dex = json.loads(DEX.read_text(encoding="utf-8"))
    rom = ROM.read_bytes()
    species = dex["species"]
    if rom.find(b"POKEMON FIRE", 0xA0, 0xB0) < 0:
        print("不是 BPRE FireRed ROM")
        return 1

    # 1) 以 BULBASAUR 签名定位表基址（槽 1），槽 0 应为全零 NONE。
    stats, tail = sig_stats_tail(species[1])
    tids = sig_types(species[1], dex)
    bulb = stats + bytes(tids) + tail
    bases = [i - STRIDE for i in range(len(rom))
             if rom.startswith(bulb, i) and (i - STRIDE) % STRIDE == 0
             and rom[i - STRIDE:i] == bytes(STRIDE)]  # NONE 全零
    if len(bases) != 1:
        print(f"表基址定位失败：候选 {[hex(b) for b in bases]}")
        return 1
    base = bases[0]
    print(f"gBaseStats @ ROM 0x{base:X} (VRAM 0x{0x08000000 + base:08X}), "
          f"stride 0x{STRIDE:X}")

    out = {}
    # 2) 槽 1..251：全国序逐字节校验。
    for i in range(1, JOHTO_END + 1):
        extract(rom, base, i, species[i], dex, out)

    # 3) ROM 槽 252..276：25 个同一填充槽（非物种）。
    filler = rom[base + FILLER_START * STRIDE:
                 base + (FILLER_START + 1) * STRIDE]
    for i in range(FILLER_START, HOENN_SLOT_START):
        if rom[base + i * STRIDE: base + (i + 1) * STRIDE] != filler:
            print(f"槽 {i} 填充槽模式被打破")
            return 1

    # 4) ROM 槽 277..411：丰缘段，签名唯一匹配（池内无同签物种——两组
    #    同签 CHARMANDER/CYNDAQUIL、CHARMELEON/QUILAVA 均在 1..251 段）。
    hoenn = species[HOENN_SPECIES_START:]
    pool = list(hoenn)
    for slot in range(HOENN_SLOT_START, HOENN_SLOT_START + len(hoenn)):
        hits = [sp for sp in pool
                if sig_matches(rom[base + slot * STRIDE:
                                   base + slot * STRIDE + 10], sp, dex)]
        if len(hits) != 1:
            print(f"槽 {slot} 匹配到 {len(hits)} 个物种: "
                  f"{[s['name'] for s in hits]}")
            return 1
        pool.remove(hits[0])
        extract(rom, base, slot, hits[0], dex, out)

    # 5) 覆盖与分布合理性（抽点对已知 FRLG 值）。
    names = [sp["name"] for sp in species if sp["name"] != "NONE"]
    missing = [n for n in names if n not in out]
    if missing:
        print(f"未覆盖物种: {missing}")
        return 1
    dist = {}
    for v in out.values():
        dist[v["friendship"]] = dist.get(v["friendship"], 0) + 1
    print(f"{len(out)} 物种 friendship 分布: {dict(sorted(dist.items()))}")
    spot = {"BULBASAUR": 70, "EEVEE": 70, "CHANSEY": 140, "MEW": 100,
            "MEWTWO": 0, "ARTICUNO": 35, "LUGIA": 0, "CELEBI": 100}
    for n, want in spot.items():
        if out[n]["friendship"] != want:
            print(f"{n} friendship {out[n]['friendship']} != 已知值 {want}")
            return 1

    OUT.write_text(json.dumps(out, indent=1, sort_keys=True) + "\n",
                   encoding="utf-8")
    print(f"写出 tools/compare/rom_truth/{OUT.name}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
