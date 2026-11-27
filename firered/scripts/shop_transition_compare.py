"""Compare Kanto and Sevii Mart BUY/SELL transitions on consecutive retail VBlanks."""

import argparse
import csv
import hashlib
import json
import os
import shutil
from contextlib import closing
from pathlib import Path

from PIL import Image

import visual_oracle as vo
from frlg import BIN, Game, ROOT, ensure_mgba, new_run_dir, require

# FireRed USA v1.0 map group and number. The clerk faces the same counter tile.
SHOPS = {"PewterCity_Mart": (6, 3), "CeruleanCity_Mart": (7, 7), "SaffronCity_Mart": (14, 5),
         "FourIsland_Mart": (35, 7), "SixIsland_Mart": (37, 4)}
FIELD = "080565B5"
MENU = {"buy": "0809ADE5", "sell": "08107EE1"}
KEYS = {0: "A", 90: "DOWN", 112: "B"}
FRAMES = 190
BUY_REGIONS = {"list_and_arrows": (80, 0, 240, 112), "money": (0, 0, 80, 32),
               "description_and_icon": (0, 112, 240, 160)}
SCREEN = (0, 0, 240, 160)


def capture_rom(work, state, mgba, shops, modes, raster=False):
    lines = []
    for shop in shops:
        group, number = SHOPS[shop]
        entry = work / f"{shop}.ss1"
        lines.extend([f"load {state}", "wait 30", f"stamp_warp UP 48 {group} {number} 2 5",
                      "wait 300", "hold UP 2", "wait 20", "hold A 2", "wait 120", f"save {entry}"])
        for mode in modes:
            dest = work / shop / mode / "rom"
            dest.mkdir(parents=True)
            lines.append(f"load {entry}")
            if mode == "sell":
                lines.extend(["hold DOWN 1", "wait 18"])
            for i in range(FRAMES):
                if i in KEYS:
                    lines.append(f"press {KEYS[i]}")
                lines.append(f"menuframe {dest / f'{i:03}.png'} {dest / 'timing.tsv'}")
                if i in KEYS:
                    lines.append(f"release {KEYS[i]}")
    trace = work / "mart-raster.tsv"
    vo.run_rom_script(work, lines, "marts", mgba,
                      env=dict(os.environ, FIRERED_FIELD_RASTER=str(trace)) if raster else None)
    if raster:
        require(trace.is_file() and trace.stat().st_size > 100, "missing retail raster trace")


def capture_port(dest, shop, mode, binary=None):
    dest.mkdir(parents=True)
    save = dest / "save.json"
    checkpoint = json.loads((ROOT / "scripts/playthrough-checkpoints/m03_to_viridian.json").read_text())
    with (dest.parent / "rom/timing.tsv").open() as trace:
        money = int(next(csv.DictReader(trace, delimiter="\t"))["money"])
    require(0 <= money <= 999999, f"invalid original wallet balance {money}")
    checkpoint["money"] = money
    save.write_text(json.dumps(checkpoint))
    with closing(Game(cwd=dest, save_path=save, binary=binary)) as game:
        game.cmd(cmd="warp", map=shop, x=2, y=5)
        game.step(300)
        game.cmd(cmd="input_frame", buttons=["up"])
        game.step(20)
        game.cmd(cmd="input_frame", buttons=["a"])
        game.step(120)
        if mode == "sell":
            game.cmd(cmd="input_frame", buttons=["down"])
            game.step(18)
        entry = game.st()["shop"]
        require(entry["phase"] == "Entry" and entry["entry_cursor"] == int(mode == "sell"),
                f"{shop} {mode}: clerk menu was not ready")
        rows = []
        for i in range(FRAMES):
            buttons = [KEYS[i].lower()] if i in KEYS else []
            game.cmd(cmd="input_frame", buttons=buttons)
            state = game.st()["shop"]
            require(state is not None, f"{shop} {mode}: left clerk interaction on frame {i}")
            rows.append({k: state.get(k) for k in ("phase", "sell", "cursor", "buy_ready", "video")})
            game.cmd(cmd="capture_frame", path=str(dest / f"{i:03}.png"))
    require(rows[89]["phase"] == "List" and rows[89]["sell"] == (mode == "sell"), "wrong Mart page")
    if mode == "buy":
        require(rows[89]["buy_ready"] and rows[89]["cursor"] == 0 and rows[100]["cursor"] == 1,
                "DOWN did not select the second stock item")
    require(rows[-1]["phase"] in ("ReturnMessage", "Entry"), "B did not return to the clerk")
    (dest / "states.json").write_text(json.dumps(rows) + "\n")


def rgb555(path):
    with Image.open(path) as im:
        require(im.size == (240, 160), f"unexpected frame size at {path}")
        return im.convert("RGB").point(lambda v: v >> 3)


def compare(directory, mode):
    rom, port = directory / "rom", directory / "port"
    with (rom / "timing.tsv").open() as trace:
        rows = list(csv.DictReader(trace, delimiter="\t"))
    require(len(rows) == FRAMES and all((int(b["vblank"]) - int(a["vblank"])) % 2**32 == 1
                for a, b in zip(rows, rows[1:])), "incomplete original display sequence")
    require(rows[0]["cb2"] == rows[-1]["cb2"] == FIELD and rows[89]["cb2"] == MENU[mode],
            "retail menu did not complete the entry and return")
    require(all(int(rows[i]["new_keys"]) & mask for i, mask in [(0, 1), (90, 128), (112, 2)]),
            "original did not receive all three input edges")
    regions = BUY_REGIONS if mode == "buy" else {"bag": SCREEN}
    pixels = {k: [] for k in regions}
    rom_black, port_black = [], []
    checked = 0
    for i, row in enumerate(rows):
        name = f"{i:03}.png"
        expected, actual = rgb555(rom / name), rgb555(port / name)
        if expected.getbbox() is None:
            rom_black.append(i)
        if actual.getbbox() is None:
            port_black.append(i)
        if row["cb2"] == MENU[mode]:
            checked += 1
            for key, region in regions.items():
                if expected.crop(region).tobytes() != actual.crop(region).tobytes():
                    pixels[key].append(i)
    black = sorted(set(rom_black) ^ set(port_black))
    return {"frames": len(rows), "rom_black_frames": rom_black, "port_black_frames": port_black,
            "different_black_frames": black, "interface_frames_compared": checked,
            "different_interface_frames": pixels, "passed": not black and not any(pixels.values())}


def compare_potion_input(work, state, mgba, binary):
    """One-frame A edges after selecting Potion at the ordinary Viridian clerk."""
    delays = [None, 1, 2, 3, 4, 5, 6, 10]
    menu = work / "viridian-list.ss1"
    lines = [f"load {state}", "wait 30", "set_var 0x4057 2", "stamp_warp UP 48 5 3 2 5",
             "wait 300", "hold UP 2", "wait 20", "hold A 2", "wait 120",
             "hold A 1", "wait 89", f"save {menu}"]
    captures = {}
    for delay in delays:
        path = work / f"potion-{delay}.png"
        lines += [f"load {menu}", "hold DOWN 1"]
        if delay is not None:
            if delay > 1:
                lines.append(f"wait {delay - 1}")
            lines.append("hold A 1")
        lines += ["wait 400", f"shot {path}"]
        captures[delay] = path
    vo.run_rom_script(work, lines, "viridian-quantity", mgba)
    # The static message window shows either the Potion description or the
    # quantity question. Exclude animated quantity arrows and walking NPCs.
    labels = {delay: rgb555(path).crop((8, 120, 232, 152)).tobytes() for delay, path in captures.items()}
    require(labels[None] != labels[10], "the late A never opened the original quantity question")
    results = []
    for delay in delays:
        require(labels[delay] in (labels[None], labels[10]), f"unrecognized original message at {delay}")
        retail = labels[delay] == labels[10]
        with closing(Game(cwd=work, binary=binary)) as game:
            game.wait("control_ready", 300)
            game.cmd(cmd="warp", map="ViridianCity_Mart", x=2, y=4)
            game.cmd(cmd="set_var", name="VAR_MAP_SCENE_VIRIDIAN_CITY_MART", value=2)
            game.step(20)
            game.wait("control_ready", 300)
            game.face("up")
            game.d.press("a")
            game.step(4)
            game.wait("shop_open", 300)
            game.shop_select()
            game.step(30)
            game.cmd(cmd="input_frame", buttons=["down"])
            if delay is not None:
                if delay > 1:
                    game.step(delay - 1)
                game.cmd(cmd="input_frame", buttons=["a"])
            game.step(400)
            shop = game.st()["shop"]
            require(shop["cursor"] == 1 and shop["stock"][1] == "POTION", "wrong item at Viridian clerk")
            prompt = shop.get("prompt")
            if prompt is not None:
                require(prompt["item"] == "POTION" and prompt["qty"] == 1 and not prompt["confirm"],
                        f"unexpected quantity prompt: {prompt}")
            results.append({"a_after_down_vblanks": delay, "rom_quantity": retail,
                            "port_quantity": prompt is not None, "passed": retail == (prompt is not None)})
    return results


def compare_scroll_and_buy(work, state, mgba, binary):
    """Scroll 6 items in SaffronCity_Mart, buy qty=2, verify SE_SHOP + wallet VBlank + exit."""
    shop = "SaffronCity_Mart"
    group, number = SHOPS[shop]
    rom_dir = work / "rom_scroll_buy"
    port_dir = work / "port_scroll_buy"
    rom_dir.mkdir(parents=True)
    port_dir.mkdir(parents=True)
    keys = {0: "A", 90: "DOWN", 104: "DOWN", 118: "DOWN", 132: "DOWN", 146: "DOWN",
            170: "A", 480: "UP", 500: "A", 740: "A", 980: "B", 1010: "B"}
    total = 1090
    lines = [f"load {state}", "wait 30", f"stamp_warp UP 48 {group} {number} 2 5",
             "wait 300", "hold UP 2", "wait 20", "hold A 2", "wait 120"]
    for i in range(total):
        if i in keys:
            lines.append(f"press {keys[i]}")
        lines.append(f"menuframe {rom_dir / f'{i:04}.png'} {rom_dir / 'timing.tsv'}")
        if i in keys:
            lines.append(f"release {keys[i]}")
    vo.run_rom_script(work, lines, "saffron-scroll-buy", mgba)
    with (rom_dir / "timing.tsv").open() as trace:
        rom_rows = list(csv.DictReader(trace, delimiter="\t"))
    start_money = int(rom_rows[0]["money"])
    save = port_dir / "save.json"
    checkpoint = json.loads((ROOT / "scripts/playthrough-checkpoints/m03_to_viridian.json").read_text())
    checkpoint["money"] = start_money
    save.write_text(json.dumps(checkpoint))
    port_money = []
    se_shop_frames = []
    with closing(Game(cwd=port_dir, save_path=save, binary=binary)) as game:
        game.cmd(cmd="warp", map=shop, x=2, y=5)
        game.step(300)
        game.cmd(cmd="input_frame", buttons=["up"])
        game.step(20)
        game.cmd(cmd="input_frame", buttons=["a"])
        game.step(120)
        sfx_prev = game.st()["sfx_total"]
        for i in range(total):
            buttons = [keys[i].lower()] if i in keys else []
            game.cmd(cmd="input_frame", buttons=buttons)
            st = game.st()
            port_money.append(st["money"])
            added = st["sfx_total"] - sfx_prev
            if added > 0:
                for ev in st["sfx"][-added:]:
                    if ev.get("name") == "SE_SHOP" and ev.get("started"):
                        se_shop_frames.append(i)
            sfx_prev = st["sfx_total"]
            game.cmd(cmd="capture_frame", path=str(port_dir / f"{i:04}.png"))
    rom_deduct = next((i for i, r in enumerate(rom_rows) if int(r["money"]) < start_money), None)
    port_deduct = next((i for i, m in enumerate(port_money) if m < start_money), None)
    rom_black, port_black = [], []
    diff_frames = {k: [] for k in BUY_REGIONS}
    for i, row in enumerate(rom_rows):
        exp, act = rgb555(rom_dir / f"{i:04}.png"), rgb555(port_dir / f"{i:04}.png")
        if exp.getbbox() is None:
            rom_black.append(i)
        if act.getbbox() is None:
            port_black.append(i)
        if row["cb2"] == MENU["buy"]:
            for key, region in BUY_REGIONS.items():
                if exp.crop(region).tobytes() != act.crop(region).tobytes():
                    diff_frames[key].append(i)
    black_diff = sorted(set(rom_black) ^ set(port_black))
    passed = (not black_diff and not any(diff_frames.values())
              and rom_deduct is not None and rom_deduct == port_deduct
              and se_shop_frames == [port_deduct])
    return {"shop": shop, "frames": total, "start_money": start_money,
            "final_rom_money": int(rom_rows[-1]["money"]), "final_port_money": port_money[-1],
            "rom_deduct_frame": rom_deduct, "port_deduct_frame": port_deduct,
            "port_se_shop_frames": se_shop_frames, "different_black_frames": black_diff,
            "different_interface_frames": diff_frames, "passed": passed}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rom", type=Path, required=True)
    parser.add_argument("--states", type=Path, help="existing visual_oracle.py setup states")
    parser.add_argument("--mgba", type=Path, default=vo.MGBA_HEADLESS)
    parser.add_argument("--shops", nargs="+", choices=SHOPS, default=list(SHOPS))
    parser.add_argument("--modes", nargs="+", choices=("buy", "sell"), default=["buy", "sell"])
    parser.add_argument("--output", type=Path)
    parser.add_argument("--port-binary", type=Path, help="use a prebuilt debug-server executable")
    parser.add_argument("--raster", action="store_true", help="record retail WIN0V writes and their scanlines")
    parser.add_argument("--quantity-boundary", action="store_true",
                        help="compare when A opens the quantity prompt after selecting Potion in Viridian")
    parser.add_argument("--scroll-and-buy", action="store_true",
                        help="compare 6-item scroll, multi-item purchase, SE_SHOP and wallet deduction in Saffron")
    args = parser.parse_args()
    vo.ROM_SRC = args.rom.resolve()
    require(hashlib.sha1(vo.ROM_SRC.read_bytes()).hexdigest() == "41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc",
            "expected FireRed USA v1.0")
    work = (args.output or new_run_dir("mart-")).resolve()
    require(not work.exists() or not any(work.iterdir()), "output directory must be empty")
    work.mkdir(parents=True, exist_ok=True)
    mgba = ensure_mgba(args.mgba)
    if args.states:
        states = args.states.resolve()
        shutil.copyfile(vo.ROM_SRC, work / "rom.gba")
    else:
        vo.build_rom_states(work, mgba, log=print)
        states = work / "states"
    if args.scroll_and_buy:
        res = compare_scroll_and_buy(work, states / "pallet_outdoor.ss1", mgba, args.port_binary)
        (work / "report.json").write_text(json.dumps(res, indent=2) + "\n")
        print(f"Saffron scroll+buy: deduct ROM/port {res['rom_deduct_frame']}/{res['port_deduct_frame']}, "
              f"SE_SHOP {res['port_se_shop_frames']}, black diff {res['different_black_frames']}, "
              f"ui diff { {k: len(v) for k, v in res['different_interface_frames'].items()} }")
        return int(not res["passed"])
    if args.quantity_boundary:
        rows = compare_potion_input(work, states / "pallet_outdoor.ss1", mgba, args.port_binary)
        with (args.port_binary or BIN).open("rb") as executable:
            digest = hashlib.file_digest(executable, "sha256").hexdigest()
        report = {"rom_sha1": hashlib.sha1(vo.ROM_SRC.read_bytes()).hexdigest(),
                  "port_binary_sha256": digest, "viridian_potion": rows}
        (work / "report.json").write_text(json.dumps(report, indent=2) + "\n")
        print(f"Viridian Potion quantity input: {sum(row['passed'] for row in rows)}/{len(rows)} matched")
        return int(not all(row["passed"] for row in rows))
    capture_rom(work, states / "pallet_outdoor.ss1", mgba, args.shops, args.modes, args.raster)
    results = {}
    for shop in args.shops:
        for mode in args.modes:
            directory = work / shop / mode
            capture_port(directory / "port", shop, mode, args.port_binary)
            result = compare(directory, mode)
            results[f"{shop}/{mode}"] = result
            print(shop, mode, len(result["different_black_frames"]), "black frame differences,",
                  {k: len(v) for k, v in result["different_interface_frames"].items()}, flush=True)
    (work / "report.json").write_text(json.dumps(results, indent=2) + "\n")
    return int(any(not r["passed"] for r in results.values()))


if __name__ == "__main__":
    raise SystemExit(main())
