"""Compare map-name windows at borders, on a door exit and on title Continue against retail FireRed."""

import argparse
import csv
import hashlib
import json
import os
import shutil
import subprocess
from contextlib import closing
from pathlib import Path

from PIL import Image

import visual_oracle as vo
from frlg import BIN, Game, ROOT, ensure_binary, ensure_mgba, new_run_dir, require


ROUTES = ("natural", "start", "reverse", "door", "continue")
# Outdoor save fixtures in map group 3; each position is verified in flash.
CONTINUE_MAPS = {"ViridianCity": (1, 24, 39), "PalletTown": (0, 6, 9),
                 "CeruleanCity": (3, 14, 19), "SixIsland": (18, 10, 10), "Route1": (19, 10, 12)}
REGION = (8, 0, 120, 22)
WINDOW_COLORS = ((12, 12, 12), (12, 14, 15), (25, 26, 26), (26, 26, 25), (31, 31, 31))
COLOR_INDEX = {color: i for i, color in enumerate(WINDOW_COLORS, 1)}


def rom_routes(work, states, mgba, routes, raster=False, continue_map="ViridianCity"):
    def record(lines, tag):
        trace = work / f"{tag}-raster.tsv"
        env = dict(os.environ, FIRERED_FIELD_RASTER=str(trace)) if raster else None
        vo.run_rom_script(work, lines, tag, mgba, env=env)
        if raster:
            require(trace.is_file() and trace.stat().st_size > 100, "headless mGBA produced no raster trace")

    border = work / "border.ss1"
    lines = [f"load {states / 'map_banner.ss1'}", "identifypopup",
             f"load {states / 'pallet_outdoor.ss1'}", "wait 30",
             "stamp_warp UP 48 3 1 24 39", "wait 240", f"save {border}"]
    if raster:
        # Loading the same state for multiple routes rewinds gMain.vblankCounter1.
        # Keep each register timeline unambiguous.
        record(lines, "border")
        lines = []
    for route in routes:
        directory = work / "rom" / route
        directory.mkdir(parents=True)
        if route == "continue":
            continue
        if raster:
            lines = [f"load {states / 'map_banner.ss1'}", "identifypopup"]
        if route == "door":
            lines.extend([f"load {states / 'house_1f.ss1'}", "hold DOWN 64", "wait 20",
                          "hold LEFT 96", "wait 400"])
        else:
            lines.append(f"load {border}")
        lines.append(f"capturepopup {route} {directory}")
        if raster:
            record(lines, route)
    if not raster:
        record(lines, "popup")
    if "continue" in routes:
        # Select SAVE from the bottom of the START menu at the same border.
        # Empty scene headers exercise FieldCB_ShowMapNameOnContinue directly.
        number, x, y = CONTINUE_MAPS[continue_map]
        lines = [f"load {border}"] if continue_map == "ViridianCity" else [
            f"load {states / 'pallet_outdoor.ss1'}", "wait 30", f"stamp_warp UP 48 3 {number} {x} {y}", "wait 240"]
        lines += ["wait 30", "hold START 2", "wait 42"]
        lines += ["hold UP 2", "wait 12"] * 3
        lines += ["hold A 2", "wait 90", "emptyquestlog"] + ["hold A 2", "wait 105"] * 7 + ["wait 120"]
        vo.run_rom_script(work, lines, "make-save", mgba)
        flash = (work / "rom.sav").read_bytes()
        ids = {int.from_bytes(flash[i+0xff4:i+0xff6], "little") for i in range(0, 28*4096, 4096)
               if flash[i+0xff8:i+0xffc] == bytes.fromhex("25200108")}
        require(ids == set(range(14)), "original SAVE did not finish writing the fourteen flash sectors")
        saved_maps = [flash[i:i+6] for i in range(0, 28*4096, 4096) if
                      flash[i+0xff4:i+0xff6] == b"\x01\x00" and flash[i+0xff8:i+0xffc] == bytes.fromhex("25200108")]
        require(saved_maps == [bytes([x, 0, y, 0, 3, number])], f"ordinary SAVE did not record {continue_map} ({x},{y})")
        menu = work / "continue-menu.ss1"
        lines = ["wait 1900", "hold START 3", "wait 240", f"save {menu}",
                 f"load {states / 'map_banner.ss1'}", "identifypopup", f"load {menu}",
                 f"capturepopup continue {work / 'rom' / 'continue'}"]
        record(lines, "title-continue")


def port_continue(directory, map_name, binary):
    first, last = 2142, 2460
    capture = directory / "startup"
    subprocess.run([str(binary), "--boot", "--boot-input", f"1901:START,{first}:A",
                    "--frames", str(last), "--startup-capture", str(capture),
                    "--screenshot", str(directory / "final.png")], cwd=directory, check=True)
    rows = []
    for line in (capture / "frames.jsonl").read_text().splitlines():
        sample = json.loads(line)
        frame, state = sample["frame"], sample["state"]
        game = state.get("game", {})
        if frame == first - 1:
            require(state.get("main_menu") and not state["started"], "Continue menu not ready for A")
        if not rows and not (state.get("started") and game.get("banner")):
            continue
        require(game["map"] == map_name, "Continue did not restore the saved map")
        require(not rows or frame == rows[-1]["boot_frame"] + 1, "missed startup frame")
        n = len(rows)
        (capture / f"{frame}.png").rename(directory / f"{n:03}.png")
        rows.append({"frame": n, "boot_frame": frame, "popup": game.get("banner"),
                     "map": game["map"], "x": game["x"], "y": game["y"], "mode": game["mode"]})
        if rows[-1]["popup"] is None:
            break
    require(rows and rows[-1]["popup"] is None, "no complete title Continue popup")
    rows[0]["vblanks_after_input"] = rows[0]["boot_frame"] - (first - 1)
    (directory / "task.json").write_text(json.dumps(rows) + "\n")
    return rows


def port_route(work, route, continue_map="ViridianCity", binary=None):
    directory = work / "port" / route
    directory.mkdir(parents=True)
    # This regular playthrough checkpoint is already at Viridian (24,39).
    save = directory / "save.json"
    shutil.copyfile(ROOT / "scripts/playthrough-checkpoints/m03_to_viridian.json", save)
    if route == "continue":
        if binary is None:
            ensure_binary()
        if continue_map != "ViridianCity":
            _, x, y = CONTINUE_MAPS[continue_map]
            state = json.loads(save.read_text())
            state.update(map=continue_map, x=x, y=y)
            save.write_text(json.dumps(state))
        return port_continue(directory, continue_map, binary or BIN)
    rows = []
    with closing(Game(save_path=save, cwd=directory, binary=binary)) as game:
        # border.ss1 has 210 post-start MUS_PEWTER VBlanks before capturepopup's
        # initial Down step; 203 idle steps + 8 Up->Down turn-beat frames = 210.
        game.step(203)
        require(game.pos() == ("ViridianCity", 24, 39), f"unexpected starting tile {game.pos()}")
        if route == "door":
            game.cmd(cmd="warp", map="PalletTown_PlayersHouse_1F", x=4, y=8)
            game.step(180)
            require(game.pos() == ("PalletTown_PlayersHouse_1F", 4, 8), "unexpected entry mat")
        for _ in range(90):
            if game.st().get("banner"):
                break
            game.cmd(cmd="input_frame", buttons=["down"])
        require(game.st().get("banner"), f"{route}: no popup after the field input")
        for age in range(301):
            state = game.st()
            popup = state.get("banner")
            game.cmd(cmd="capture_frame", path=str(directory / f"{age:03}.png"))
            rows.append({"frame": age, "popup": popup, "map": state["map"],
                         "x": state["x"], "y": state["y"], "mode": state["mode"]})
            if popup is None:
                break
            buttons = []
            if route == "start" and age == 36:
                buttons = ["start"]
            if route == "reverse" and 36 <= age < 72:
                buttons = ["up"]
            game.cmd(cmd="input_frame", buttons=buttons)
        require(rows[-1]["popup"] is None, "map-name popup did not finish")
    (directory / "task.json").write_text(json.dumps(rows) + "\n")
    return rows


def window_pixels(path):
    with Image.open(path) as image:
        require(image.size == (240, 160), f"{path}: expected a 240x160 field frame")
        pixels = iter(image.convert("RGB").crop(REGION).tobytes())
        return bytes(COLOR_INDEX.get((r >> 3, g >> 3, b >> 3), 0)
                     for r, g, b in zip(pixels, pixels, pixels))


def window_body(path):
    # At position -24 the entire window interior covers these pixels. Keep
    # faded colours and the black portions outside the outward door wipe.
    with Image.open(path) as image:
        return bytes(channel >> 3 for channel in image.convert("RGB").crop((8, 0, 120, 16)).tobytes())


def replay_scroll_requests(rows, displays, previous_display):
    """Predict line-zero BG0VOFS from SetGpuReg requests and VBlank, ignoring register-write rows."""
    seed = previous_display if previous_display is not None else displays[0]
    published = shadow = int(rows[seed]["bg0vofs"])
    vblank = rows[seed]["vblank"]
    queued = False
    samples = {index: frame for frame, index in enumerate(displays) if index > seed}
    different = []
    for index in range(seed + 1, displays[-1] + 1):
        row = rows[index]
        if row["vblank"] != vblank:
            vblank = row["vblank"]
            if queued:
                published, queued = shadow, False
        if row["event"] == "request":
            shadow = int(row["requested"])
            if int(row["dispcnt"], 16) & 0x80 or 161 <= int(row["scanline"]) <= 225:
                published = shadow
            else:
                queued = True
        if index in samples and published != int(row["bg0vofs"]):
            different.append(samples[index])
    return {"compared_frames": len(samples), "different_frames": different}


def raster_evidence(path, tasks, port, differences):
    """Join the last uninterrupted display sequence to its captured screenshots."""
    with path.open() as handle:
        rows = list(csv.DictReader(handle, delimiter="\t"))
    displays = [i for i, row in enumerate(rows) if row["event"] == "display"][-len(tasks):]
    require([int(rows[i]["vblank"]) for i in displays] == [r["vblank"] for r in tasks],
            "raster has a different display timeline from the captured game")
    previous = next((i for i in range(displays[0] - 1, -1, -1) if rows[i]["event"] == "display"), None)
    events = rows[previous + 1 if previous is not None else 0:]
    # Task_MapNamePopup's SetGpuReg(BG0VOFS) call in the pinned BPRE v1.0.
    requests = [row for row in events if row["event"] == "request" and row["caller"] == "080982E7"]
    require(requests, "missing SetGpuReg request trace; rebuild the headless driver")
    observations = []
    for frame in differences:
        display = rows[displays[frame]]
        popup = port[frame]["popup"]
        attempts = [r for r in requests if r["vblank"] == display["vblank"]]
        observation = {
            "frame": frame, "vblank": int(display["vblank"]), "displayed_scroll": int(display["bg0vofs"]),
            "port_scroll": popup["published_scroll"] if popup else None,
            "requests": [{"scroll": int(r["requested"]), "scanline": int(r["scanline"]),
                          "forced_blank": bool(int(r["dispcnt"], 16) & 0x80)} for r in attempts],
        }
        phases = {r["event"]: int(r["scanline"]) for r in events if r["vblank"] == display["vblank"]
                  and r["event"] in ("sound_start", "sound_end", "read_keys")}
        if phases:
            observation["callback_scanlines"] = phases
        observations.append(observation)
    return {"display_frames": len(displays), "popup_scroll_requests": len(requests),
            "request_replay": replay_scroll_requests(rows, displays, previous),
            "different_windows": observations}


def compare(work, route, port):
    rom_dir, port_dir = (work / side / route for side in ("rom", "port"))
    with (rom_dir / "task.tsv").open() as handle:
        rom = [{k: int(v) for k, v in row.items()} for row in csv.DictReader(handle, delimiter="\t")]
    require(rom[0]["phase"] == 0 and rom[-1]["phase"] == -1, f"{route}: incomplete ROM capture")
    require(all(row["frame"] == i and (row["vblank"] - rom[0]["vblank"]) % 2**32 == i
                for i, row in enumerate(rom)), f"{route}: missed a ROM VBlank")
    different_pixels, different_tasks, different_body = [], [], []
    for i in range(min(len(rom), len(port))):
        name = f"{i:03}.png"
        if window_pixels(rom_dir / name) != window_pixels(port_dir / name):
            different_pixels.append(i)
        if rom[i]["position"] == -24 and window_body(rom_dir / name) != window_body(port_dir / name):
            different_body.append(i)
        popup = port[i]["popup"] or {"phase": -1, "hold": 0, "position": 0, "reshow": False}
        if any(popup[k] != rom[i][k] for k in ("phase", "hold", "position", "reshow")):
            different_tasks.append(i)
    passed = len(rom) == len(port) and not different_pixels and not different_tasks and not different_body
    result = {"rom_frames": len(rom), "port_frames": len(port), "different_window_frames": different_pixels,
              "different_task_frames": different_tasks, "different_body_frames": different_body, "passed": passed}
    if route == "continue":
        with (rom_dir / "entry.tsv").open() as handle:
            ticks = [int(row["vblank"]) for row in csv.DictReader(handle, delimiter="\t")]
        require(ticks and ticks[-1] == rom[0]["vblank"] and
                all((tick - ticks[0]) % 2**32 == i for i, tick in enumerate(ticks)),
                "incomplete original Continue input-to-task trace")
        elapsed = {"rom": len(ticks) - 1, "port": port[0]["vblanks_after_input"]}
        result["input_to_task_vblanks"] = elapsed
        result["passed"] &= elapsed["rom"] == elapsed["port"]
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rom", type=Path, required=True, help="FireRed USA BPRE v1.0")
    parser.add_argument("--mgba", type=Path, default=vo.MGBA_HEADLESS)
    parser.add_argument("--states", type=Path, help="reuse visual_oracle.py --setup-only states")
    parser.add_argument("--output", type=Path, help="empty evidence directory under the checkout by default")
    parser.add_argument("--routes", nargs="+", choices=ROUTES, default=ROUTES)
    parser.add_argument("--continue-map", choices=CONTINUE_MAPS, default="ViridianCity")
    parser.add_argument("--port-binary", type=Path, help="use a prebuilt release debug-server executable")
    parser.add_argument("--raster", action="store_true", help="record SetGpuReg requests, hardware writes and scanline-zero BG0VOFS")
    args = parser.parse_args()
    digest = hashlib.sha1(args.rom.read_bytes()).hexdigest()
    require(digest == "41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc", "expected FireRed USA BPRE v1.0")
    work = (args.output or new_run_dir("popup-")).resolve()
    require(not work.exists() or not any(work.iterdir()), "use an empty output directory")
    work.mkdir(parents=True, exist_ok=True)
    vo.ROM_SRC = args.rom.resolve()
    mgba = ensure_mgba(args.mgba)
    states = args.states.resolve() if args.states else work / "states"
    if args.states:
        shutil.copyfile(vo.ROM_SRC, work / "rom.gba")
    else:
        vo.build_rom_states(work, mgba)
    rom_routes(work, states, mgba, args.routes, args.raster, args.continue_map)
    routes = {}
    for route in args.routes:
        port = port_route(work, route, args.continue_map, args.port_binary.resolve() if args.port_binary else None)
        result = compare(work, route, port)
        if args.raster:
            tag = "title-continue" if route == "continue" else route
            with (work / "rom" / route / "task.tsv").open() as f:
                tasks = [{"vblank": int(r["vblank"])} for r in csv.DictReader(f, delimiter="\t")]
            result["raster"] = raster_evidence(work / f"{tag}-raster.tsv", tasks, port, result["different_window_frames"])
            result["passed"] &= not result["raster"]["request_replay"]["different_frames"]
        routes[route] = result
        print(f"{route}: ROM/port {result['rom_frames']}/{result['port_frames']} frames, "
              f"{len(result['different_window_frames'])} window and "
              f"{len(result['different_body_frames'])} window body and "
              f"{len(result['different_task_frames'])} task differences", flush=True)
        if "input_to_task_vblanks" in result:
            print("Continue A to task (VBlanks):", result["input_to_task_vblanks"])
    (work / "report.json").write_text(json.dumps({"rom_sha1": digest, "continue_map": args.continue_map, "routes": routes}, indent=2) + "\n")
    return 0 if all(row["passed"] for row in routes.values()) else 1


if __name__ == "__main__":
    raise SystemExit(main())
