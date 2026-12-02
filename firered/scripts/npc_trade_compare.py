#!/usr/bin/env python3
"""Compare the nine Kanto NPC exchanges from the first slide through the field callback."""
import argparse
import csv
import hashlib
import json
import shutil
from contextlib import closing
from pathlib import Path

import visual_oracle as vo
from frlg import BIN, ROOT, Game, ensure_binary, ensure_mgba, new_run_dir, require
from move_anim_sweep import diff_px

DEFAULT_FRAMES = 2200

# BPRE map group, map number, approach tile, facing, requested and received species.
TRADERS = {
    "Elyssa": ("VermilionCity_House2", 9, 4, 4, 3, "down", "SPEAROW", 21, "FARFETCHD", 83),
    "Reyley": ("Route2_House", 15, 1, 7, 1, "down", "ABRA", 63, "MR_MIME", 122),
    "Dontae": ("CeruleanCity_House3", 7, 2, 2, 3, "up", "POLIWHIRL", 61, "JYNX", 124),
    "Saige": ("UndergroundPath_NorthEntrance", 1, 30, 5, 5, "down", "NIDORAN_M", 32, "NIDORAN_F", 29),
    "Clifton": ("CinnabarIsland_PokemonLab_Lounge", 12, 2, 4, 7, "up", "RAICHU", 26, "ELECTRODE", 101),
    "Norma": ("CinnabarIsland_PokemonLab_Lounge", 12, 2, 10, 6, "up", "VENONAT", 48, "TANGELA", 114),
    "Haden": ("Route18_EastEntrance_2F", 26, 1, 5, 4, "up", "GOLDUCK", 55, "LICKITUNG", 108),
    "Turner": ("Route11_EastEntrance_2F", 22, 1, 7, 4, "up", "NIDORINO", 33, "NIDORINA", 30),
    "Garett": ("CinnabarIsland_PokemonLab_ExperimentRoom", 12, 4, 11, 7, "down", "PONYTA", 77, "SEEL", 86),
}


def retail(work, states, mgba, trader, opening_frames, confirm_wait=0, post_return_frames=0):
    _, group, num, x, y, face, name, offered, _, received = trader
    dest = work / "rom"
    dest.mkdir()
    lines = [f"load {states}/battle_oaks_lab_rival.ss1", "grab_party_mon 0",
             f"load {states}/pallet_outdoor.ss1", "put_party_mon 0", f"set_trade_offer {offered} {name}",
             f"stamp_warp UP 48 {group} {num} {x} {y}", f"wait_warp_settle {group} {num}",
             f"hold {face.upper()} 2", "wait 10",
             f"save {work}/trader.ss1",
             f"capturetrade {offered} {received} {dest} {opening_frames} {confirm_wait} {post_return_frames}"]
    vo.run_rom_script(work, lines, "trade", mgba)
    with (dest / "trade.tsv").open() as handle:
        rows = list(csv.DictReader(handle, delimiter="\t"))
    ticks = [int(r["vblank"]) for r in rows]
    require(all((b-a) % 2**32 == 1 for a, b in zip(ticks, ticks[1:])), "discontinuous original trade")
    phase = [int(r["state"]) for r in rows]
    require(phase[0] == 1 and phase[-1] == -1 and all(s in phase for s in (10, 11, 12, 66, 71, 72, 73, 74)),
            "missing original trade phase")
    confirm = phase.index(71)
    accept = confirm + 5 + confirm_wait
    require(rows[confirm+2]["input"] == "B" and phase[confirm:accept] == [71]*(accept-confirm), "B advanced the exchange")
    require(rows[accept]["input"] == "A" and phase[accept:accept+2] == [72, 73], "wrong confirmation edge")
    species = [int(r["species"]) for r in rows]
    require(species == [offered]*(accept+1) + [received]*(len(rows)-accept-1), "unexpected trade party write")
    require(phase.index(10) == 61 and [int(r["mon_x"]) for r in rows[:61]] == list(range(-60, 121, 3)),
            "opening did not start at the first departing-mon slide callback")
    with (dest / "sound.tsv").open() as source:
        starts = [[int(row["frame"]), int(row["song"])] for row in csv.DictReader(source, delimiter="\t")]
    post_return_rng = None
    if post_return_frames > 0 and (dest / "post_return.tsv").is_file():
        with (dest / "post_return.tsv").open() as post_src:
            post_rows = list(csv.DictReader(post_src, delimiter="\t"))
            if post_rows and "rng" in post_rows[0] and post_rows[0]["rng"]:
                post_return_rng = int(post_rows[0]["rng"])
    return {"confirmation": confirm, "swap": accept+1, "return_to_field_entry": phase.index(-1),
            "to_field_callback": len(rows)-1, "se_starts": starts,
            "consecutive_pictures": min(opening_frames, phase.index(-1)),
            "post_return_frames": post_return_frames,
            "post_return_rng": post_return_rng,
            "wireless_sequence": rows[0]["cable"] == "0", "opening_y": int(rows[0]["mon_y"]),
            "phase_changes": [[i, s] for i, s in enumerate(phase) if i == 0 or s != phase[i-1]]}


def port(work, trader, binary, opening_frames, confirm_wait=0, post_return_frames=0, post_return_rng=None):
    mapname, _, _, x, y, face, name, _, received, _ = trader
    dest = work / "port"
    dest.mkdir()
    save = dest / "save.json"
    shutil.copyfile(ROOT / "scripts/playthrough-checkpoints/m03_to_viridian.json", save)
    with closing(Game(cwd=dest, save_path=save, binary=binary)) as game:
        game.cmd(cmd="reset_party")
        game.cmd(cmd="give_pokemon", species=name, level=5)
        game.cmd(cmd="warp", map=mapname, x=x, y=y)
        game.wait("control_ready", 600)
        game.face(face)
        game.interact(stop_at_choice=True)
        game.tap("a")
        for _ in range(600):
            picker = game.st().get("party_choose_native") or {}
            if picker.get("ready") and picker.get("task") == "Picker":
                break
            game.step(1)
        else:
            raise AssertionError("trade party picker did not open")
        require(picker["slot"] == 0 and game.st()["party"][0]["sp"] == name, "wrong offered party slot")
        game.tap("a")
        for step in range(900):
            game.cmd(cmd="input_frame", buttons=["a"] if step % 24 == 1 else [])
            state = game.st()
            if state.get("trade_scene"):
                break
        else:
            raise AssertionError("trade scene did not start")
        require(state["trade_scene"]["frame"] == 0, "missed the port opening")
        confirm = None
        swapped = None
        return_entry = None
        starts = []
        total = state["sfx_total"]
        phases = []
        for i in range(4000 + confirm_wait):
            scene = state.get("trade_scene")
            added = state["sfx_total"] - total
            if added and scene:
                require(0 < added <= len(state["sfx"]), "missed port sound requests")
                starts.extend([i, event["id"]] for event in state["sfx"][-added:]
                              if event["source"] in ("play-se", "play-fanfare") and event["started"])
            total = state["sfx_total"]
            if i < opening_frames and scene:
                game.cmd(cmd="capture_frame", path=str(dest / f"{i:04}.png"))
            phase = scene.get("phase") if scene else -1
            if phase is not None and (not phases or phase != phases[-1][1]):
                phases.append([i, phase])
            if scene and scene["stage"] == "Confirmation" and confirm is None:
                confirm = i
            if state["party"][0]["sp"] == received and swapped is None:
                swapped = i
            if not scene and swapped is not None:
                if return_entry is None:
                    return_entry = i
                    require(confirm is not None and swapped == confirm + 6 + confirm_wait, "wrong port A-to-party-write edge")
                returning = state.get("trade_return")
                if returning is None or returning["local_state"] == 5:
                    control_ready_at = None
                    if post_return_frames > 0:
                        if post_return_rng is not None:
                            game.cmd(cmd="set_rng", seed=post_return_rng)
                        game.cmd(cmd="capture_frame", path=str(dest / "post_0000.png"))
                        for k in range(1, post_return_frames):
                            game.cmd(cmd="input_frame", buttons=["a"] if k == 110 else [])
                            st = game.st()
                            if control_ready_at is None and not st.get("script_running") and not st.get("dialogue"):
                                control_ready_at = k
                            game.cmd(cmd="capture_frame", path=str(dest / f"post_{k:04}.png"))
                    return {"confirmation": confirm, "swap": swapped, "return_to_field_entry": return_entry,
                            "to_field_callback": i if returning else None, "phase_changes": phases,
                            "se_starts": starts, "post_control_ready_at": control_ready_at}
            age = i + 1 - confirm if confirm is not None else None
            game.cmd(cmd="input_frame", buttons=["b"] if age == 2 else ["a"] if age == 5 + confirm_wait else [])
            state = game.st()
            if age in (1, 2, 3, 4):
                require(state.get("trade_scene", {}).get("stage") == "Confirmation", "B advanced the port trade")
        raise AssertionError("port did not finish the trade")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rom", type=Path, default=vo.ROM_SRC if vo.ROM_SRC.is_file()
                        else ROOT.parent / "assets/Pokemon - Fire Red.GBA")
    parser.add_argument("--states", type=Path, help="original lab and Pallet states from the visual oracle")
    parser.add_argument("--mgba", type=Path)
    parser.add_argument("--port-binary", type=Path)
    replay = parser.add_mutually_exclusive_group()
    replay.add_argument("--rom-only", action="store_true", help="retain an original movie for future builds")
    replay.add_argument("--reference-run", type=Path, help="compare with the original pictures from this run")
    parser.add_argument("--traders", nargs="+", choices=TRADERS, default=list(TRADERS))
    parser.add_argument("--frames", "--opening-frames", dest="frames", type=int, default=DEFAULT_FRAMES,
                        help="maximum consecutive exchange pictures, including its final fade")
    parser.add_argument("--confirm-wait", type=int, default=0, help="extra idle VBlanks before confirming with A")
    parser.add_argument("--post-return-frames", type=int, default=0,
                        help="extra field frames after to_field_callback (dismissing trader dialogue at post=110)")
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    require(args.frames > 0 and args.confirm_wait >= 0 and args.post_return_frames >= 0,
            "frame count must be positive and waits nonnegative")
    work = (args.output or new_run_dir("npc-trade-")).resolve()
    require(not work.exists() or not any(work.iterdir()), "use an empty output directory")
    work.mkdir(parents=True, exist_ok=True)
    vo.ROM_SRC = args.rom.resolve()
    digest = hashlib.sha1(vo.ROM_SRC.read_bytes()).hexdigest()
    require(digest == "41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc", "expected BPRE v1.0")
    if not args.rom_only and not args.port_binary:
        ensure_binary()
    binary = (args.port_binary or BIN).resolve()
    reference = args.reference_run.resolve() if args.reference_run else None
    saved = json.loads((reference / "report.json").read_text()) if reference else None
    if saved:
        require(saved["rom_sha1"] == digest, "retail reference has a different ROM")
        require(saved.get("confirm_wait", 0) == args.confirm_wait, "retail confirmation wait differs")
    mgba = None if reference else ensure_mgba(args.mgba.resolve() if args.mgba else None)
    states = args.states.resolve() if args.states else work / "states"
    if not args.states and not reference:
        vo.build_rom_states(work, mgba)
    report = {"rom_sha1": digest, "traders": {}}
    if not args.rom_only:
        with binary.open("rb") as handle:
            report["port_binary_sha256"] = hashlib.file_digest(handle, "sha256").hexdigest()
    report["confirm_wait"] = args.confirm_wait
    for trainer in args.traders:
        dest = work / trainer
        dest.mkdir()
        data = TRADERS[trainer]
        if reference:
            original = saved["traders"][trainer]["rom"]
            rom_pictures = reference / trainer / "rom"
        else:
            shutil.copyfile(vo.ROM_SRC, dest / "rom.gba")
            original = retail(dest, states, mgba, data, args.frames, args.confirm_wait, args.post_return_frames)
            rom_pictures = dest / "rom"
        if args.rom_only:
            report["traders"][trainer] = {"rom": original}
            continue
        result = port(dest, data, binary, args.frames, args.confirm_wait,
                      args.post_return_frames, original.get("post_return_rng"))
        pixels = []
        original_end = next(i for i, phase in original["phase_changes"] if phase == -1)
        frames = min(args.frames, original_end, result["return_to_field_entry"])
        require(original.get("consecutive_pictures", 0) >= frames, "record more consecutive retail pictures")
        for frame in range(frames):
            filename = f"{frame:04}.png"
            count, _ = diff_px(vo.load(rom_pictures / filename), vo.load(dest / "port" / filename))
            pixels.append(count)
        first_difference = next((i for i, count in enumerate(pixels) if count), None)
        post_pixels = []
        for k in range(args.post_return_frames):
            filename = f"post_{k:04}.png"
            count, _ = diff_px(vo.load(rom_pictures / filename), vo.load(dest / "port" / filename))
            post_pixels.append(count)
        first_post_difference = next((i for i, count in enumerate(post_pixels) if count), None)
        post_ok = (args.post_return_frames == 0
                   or (first_post_difference is None
                       and (args.post_return_frames <= 110 or result.get("post_control_ready_at") is not None)))
        confirmation_matches = original["confirmation"] == result["confirmation"]
        return_matches = original_end == result["return_to_field_entry"]
        full_span = frames == original_end == result["return_to_field_entry"]
        phase_matches = original["phase_changes"] == result["phase_changes"]
        callback_matches = original["to_field_callback"] == result["to_field_callback"]
        se_matches = original.get("se_starts") == result["se_starts"] if "se_starts" in original else None
        passed = (full_span and phase_matches and callback_matches and se_matches is True
                  and first_difference is None and post_ok)
        report["traders"][trainer] = {
            "rom": original, "port": result, "opening_different_pixels": pixels,
            "first_unequal_opening_picture": first_difference,
            "post_return_different_pixels": post_pixels,
            "first_unequal_post_return_picture": first_post_difference,
            "confirmation_matches": confirmation_matches, "return_to_field_entry_matches": return_matches,
            "full_exchange_compared": full_span, "phase_changes_match": phase_matches,
            "field_callback_matches": callback_matches, "equal_pictures": sum(count == 0 for count in pixels),
            "se_starts_match": se_matches,
            "passed": passed,
        }
        post_summary = (f", post-return {sum(v != 0 for v in post_pixels)}/{len(post_pixels)} diff "
                        f"(first {first_post_difference})" if args.post_return_frames > 0 else "")
        print(f"{trainer}: confirmation ROM/port {original['confirmation']}/{result['confirmation']}, "
              f"{sum(v != 0 for v in pixels)}/{len(pixels)} different pictures, first difference {first_difference}, "
              f"field callback ROM/port {original['to_field_callback']}/{result['to_field_callback']}{post_summary}", flush=True)
    (work / "report.json").write_text(json.dumps(report, indent=2) + "\n")
    return int(not args.rom_only and any(not r["passed"] for r in report["traders"].values()))


if __name__ == "__main__":
    raise SystemExit(main())
