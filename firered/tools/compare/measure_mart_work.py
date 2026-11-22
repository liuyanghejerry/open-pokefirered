#!/usr/bin/env python3
"""Measure native Mart text rendering across the game's authored stock lists.

In a private ROM copy, redirect Pewter's pokemart operand to each existing
stock table. The clerk, input, text renderer, GPU transfers, and CB2 routines
all run from the original game. A normal trip through each shop can be tested
separately with shop_transition_compare.py.
"""

import argparse
import csv
import hashlib
import json
import re
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "scripts"))
import shop_transition_compare as mart
import visual_oracle as vo
from frlg import ensure_mgba, require


def stock_lists(reference):
    defines = (reference / "include/constants/items.h").read_text()
    ids = {name: int(value) for name, value in re.findall(r"^#define\s+(ITEM_\w+)\s+(\d+)\b", defines, re.M)}
    stocks = {}
    for script in sorted((reference / "data/maps").glob("*/scripts.inc")):
        source = script.read_text()
        for label in re.findall(r"^\s*pokemart\s+(\w+)", source, re.M):
            entries = source.split(label + "::", 1)[1].split("ITEM_NONE", 1)[0]
            names = re.findall(r"\.2byte (ITEM_\w+)", entries)
            require(names, f"missing native stock for {label}")
            stocks[label] = (names, b"".join(struct.pack("<H", ids[n]) for n in names + ["ITEM_NONE"]))
    return stocks


def measure(directory, state, mgba, names):
    trace = directory / "frames.tsv"
    lines = [f"load {state}", "wait 30", "stamp_warp UP 48 6 3 2 5", "wait 300",
             "hold UP 2", "wait 20", "hold A 2", "wait 120"]
    # Visit CANCEL and return all the way to the first item. Hold nothing
    # between edges so each redraw receives a fresh key press.
    positions = list(range(1, len(names) + 1)) + list(range(len(names) - 1, -1, -1))
    edges = {85 + 22*i: ("DOWN" if i < len(names) else "UP", pos) for i, pos in enumerate(positions)}
    for frame in range(max(edges) + 20):
        button = "A" if frame == 0 else edges.get(frame, (None, 0))[0]
        if button:
            lines.append(f"press {button}")
        lines.append(f"menuframe - {trace}")
        if button:
            lines.append(f"release {button}")
    vo.run_rom_script(directory, lines, "stock", mgba)
    with trace.open() as handle:
        rows = list(csv.DictReader(handle, delimiter="\t"))
    require(all((int(b["vblank"]) - int(a["vblank"])) % 2**32 == 1 for a, b in zip(rows, rows[1:])),
            "incomplete display sequence")
    ready = next(i for i, row in enumerate(rows) if row["cb2"] == mart.MENU["buy"])
    actions = []
    for index, (button, position) in edges.items():
        require(int(rows[index]["new_keys"]) & (128 if button == "DOWN" else 64), "missing menu input")
        held = next(k for k in range(18) if rows[index+k]["play_ticks"] != rows[index-1]["play_ticks"])
        actions.append({"button": button, "item": (names + ["CANCEL"])[position], "held_vblanks": held})
    return {"stock": names, "buy_callback_frame": ready, "selections": actions}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rom", type=Path, required=True)
    parser.add_argument("--reference", type=Path, required=True)
    parser.add_argument("--states", type=Path, required=True, help="visual_oracle.py setup states")
    parser.add_argument("--mgba", type=Path, default=vo.MGBA_HEADLESS)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    rom = args.rom.read_bytes()
    require(hashlib.sha1(rom).hexdigest() == "41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc", "expected BPRE v1.0")
    work = args.output.resolve()
    require(not work.exists() or not any(work.iterdir()), "output directory must be empty")
    work.mkdir(parents=True, exist_ok=True)
    mgba = ensure_mgba(args.mgba)
    stocks = stock_lists(args.reference)
    def pointer(stock):
        return struct.pack("<I", 0x08000000 + rom.index(stock))
    clerk_pointer = pointer(stocks["PewterCity_Mart_Items"][1])
    require(rom.count(clerk_pointer) == 1, "ambiguous clerk operand")
    operand = rom.index(clerk_pointer)
    results = {}
    for label, (names, stock) in stocks.items():
        directory = work / label
        directory.mkdir()
        payload = bytearray(rom)
        payload[operand:operand+4] = pointer(stock)
        copy = directory / "rom.gba"
        copy.write_bytes(payload)
        try:
            results[label] = measure(directory, args.states.resolve() / "pallet_outdoor.ss1", mgba, names)
        finally:
            copy.unlink()
    (work / "report.json").write_text(json.dumps(results, indent=2) + "\n")
    print(f"{len(results)} stock lists, {sum(len(r['selections']) for r in results.values())} ordinary cursor inputs")


if __name__ == "__main__":
    main()
