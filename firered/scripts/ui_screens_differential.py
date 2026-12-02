#!/usr/bin/env python3
"""Full-Screen Overworld/UI Differential & Headless Layout/Palette/Transition/SFX Suite (`ui01`–`ui05`).

Runs over shared 128 KiB BPRE v1.0 flash `.sav` fixtures (`firered-app --export-sav`), co-driving
retail Pokémon FireRed (US BPRE v1.0) in `mgba-headless` when available alongside `firered-app`
(and running deterministic headless `.sav` roundtrip + pixel/palette/transition/SFX verification
with clean `[ROM-SKIP]` logging when local ROM is absent or `--no-mgba` is specified):

  ui01-pc_storage    Someone's/Bill's PC `MOVE POKéMON` box scroll (`BOX 1 <-> BOX 2`), grab/place,
                     `SUMMARY` sub-page (`Info -> Skills -> Known Moves`), & `MOVE ITEMS` (`Take`/`Give`)
  ui02-pokedex       `START -> POKéDEX` TOC (`128/256` BGM) -> `NUMERICAL` -> `Mon` (`CryNoDuckingRs`
                     vol 125 + footprint) -> `AREA` -> close (`256/256` BGM restore)
  ui03-summary       `START -> POKéMON -> SUMMARY` (`Info -> Skills -> Known Moves` -> `A` detail cursor
                     traversal -> `B` -> `Down`/`Up` mon switch cries -> close)
  ui04-party_menu    6-slot + `CANCEL` cursor traversal, `"Move to where?"` + `SWITCH` 8px/frame slot
                     slide animation (`Task_SlideSelectedSlotsOffscreen`/`Onscreen`), & `B` cancel
  ui05-bag_pouch_tm  `BAG` pocket switch bag-tilt/`WIN0` circle (`ITEMS -> KEY ITEMS -> POKE BALLS`),
                     `BERRY POUCH` open/scroll/return, & `TM CASE` (`HM01` sticker + Normal/Water/Ground
                     disc palette swaps) -> return to overworld

Usage:
    SDL_AUDIODRIVER=dummy python3 -B firered/scripts/ui_screens_differential.py --list
    SDL_AUDIODRIVER=dummy python3 -B firered/scripts/ui_screens_differential.py [--mgba | --no-mgba] [--only ui01,ui04]
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import shutil
import subprocess
import sys
import time
from collections.abc import Callable
from pathlib import Path

os.environ.setdefault("SDL_AUDIODRIVER", "dummy")

SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

import visual_oracle as vo  # noqa: E402
from bag_containers_regression import (  # noqa: E402
    _bag_pocket_switch,
    _open_pouch_from_bag,
    _open_tm_case_from_bag,
)
from frlg import (  # noqa: E402
    BIN,
    ROOT,
    Game,
    ensure_binary,
    ensure_mgba,
    find_firered_rom,
    new_run_dir,
    require,
)
from move_anim_sweep import diff_px  # noqa: E402
from pc_storage_regression import (  # noqa: E402
    _close_menus_to_overworld,
    _open_field_bag_ready,
    _wait_for,
    close_storage_all,
    enter_storage_option,
    exit_storage_to_root,
    idle_storage,
    open_center_pc,
    logoff_center_pc,
    scroll_to_box,
    select_box_slot,
    storage_popup_action,
)
from save_builder import SaveBuilder  # noqa: E402
from scenarios import _open_start_root  # noqa: E402
from ui_cards_options_regression import (  # noqa: E402
    _close_start_to_overworld,
    _dex_screen,
    _dex_top_cursor,
    _open_party_summary,
)

GBA_SAV_SIZE = 131072
BPRE_SHA1 = "41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc"

CASES: list[tuple[str, str, Callable[[], None]]] = []
ARTIFACTS_DIR: Path | None = None
MGBA_MODE: str = "auto"  # "auto" | "require" | "off"
MGBA_BASE_CACHE: dict[str, Path] | None = None


def case(cid: str, desc: str):
    def _wrap(fn: Callable[[], None]):
        CASES.append((cid, desc, fn))
        return fn
    return _wrap


def _new_sfx(g: Game, seen_total: int) -> tuple[list[dict], int]:
    st = g.st()
    total = int(st.get("sfx_total", 0))
    added = total - seen_total
    recent = st.get("sfx") or []
    events = recent[-added:] if added > 0 else []
    return events, total


def _capture_png(g: Game, path: Path):
    path.parent.mkdir(parents=True, exist_ok=True)
    g.cmd(cmd="capture_frame", path=str(path.resolve()))
    img = vo.load(path)
    require(img.size == (240, 160), f"expected 240x160 PNG at {path}, got {img.size}")
    return img


def _region_unique_colors(img, x0: int, y0: int, x1: int, y1: int) -> set[tuple[int, int, int]]:
    raw = img.crop((max(0, x0), max(0, y0), min(240, x1), min(160, y1))).convert("RGB").tobytes()
    return {(raw[i], raw[i + 1], raw[i + 2]) for i in range(0, len(raw), 3)}


def _region_diff_px(a, b, x0: int, y0: int, x1: int, y1: int) -> int:
    ra = a.crop((max(0, x0), max(0, y0), min(240, x1), min(160, y1))).convert("RGB").tobytes()
    rb = b.crop((max(0, x0), max(0, y0), min(240, x1), min(160, y1))).convert("RGB").tobytes()
    return sum(ra[i:i + 3] != rb[i:i + 3] for i in range(0, len(ra), 3))


def _build_shared_ui_save_builder(*, bills_pc: bool = True) -> SaveBuilder:
    sb = SaveBuilder(player_name="RED", rival_name="BLUE", trainer_id=0x24681357)
    sb.data["text_speed"] = 2
    sb.money(50000)
    sb.position("ViridianCity_PokemonCenter_1F", 11, 2, facing=1)
    sb.flag("FLAG_SYS_POKEMON_GET", True)
    sb.flag("FLAG_SYS_POKEDEX_GET", True)
    sb.flag("FLAG_OPENED_START_MENU", True)
    sb.flag("FLAG_SYS_SAW_HELP_SYSTEM_INTRO", True)
    if bills_pc:
        sb.flag("FLAG_SYS_NOT_SOMEONES_PC", True)

    # 6-slot full party for cursor wrap, Switch slide, and Summary multi-move/mon-switch checks
    sb.party_add(
        "PIKACHU", 25,
        moves=["THUNDERBOLT", "QUICK_ATTACK", "IRON_TAIL", "THUNDER_WAVE"],
        pp=[15, 30, 15, 20],
        ivs=[31] * 6,
    )
    sb.party_add("BULBASAUR", 18, moves=["VINE_WHIP", "TACKLE", "GROWL", "LEECH_SEED"])
    sb.party_add("CHARMANDER", 18, moves=["EMBER", "SCRATCH", "GROWL", "METAL_CLAW"])
    sb.party_add("SQUIRTLE", 18, moves=["WATER_GUN", "WITHDRAW", "TACKLE", "BUBBLE"])
    sb.party_add("PIDGEY", 15, moves=["GUST", "TACKLE", "SAND_ATTACK"])
    sb.party_add("EEVEE", 20, moves=["TACKLE", "TAIL_WHIP", "HELPING_HAND"])

    sb.dex_caught(["BULBASAUR", "CHARMANDER", "SQUIRTLE", "PIDGEY", "PIKACHU", "EEVEE"])

    # Boxed Pokémon for Move Pokémon & Move Items
    sb.pc_box_add(0, "BULBASAUR", 15, held_item="LEFTOVERS", moves=["VINE_WHIP", "TACKLE"])
    sb.pc_box_add(0, "CHARMANDER", 15, moves=["EMBER", "SCRATCH"])
    sb.pc_box_add(0, "SQUIRTLE", 15, held_item="MYSTIC_WATER", moves=["WATER_GUN", "WITHDRAW"])
    sb.pc_box_add(1, "RAICHU", 30, moves=["THUNDERBOLT", "QUICK_ATTACK"])

    # 3 main pockets + Berry Pouch + TM Case (Normal HM01, Water TM03, Ground TM26)
    sb.data["bag"]["slots"] = [
        ["POTION", 5],
        ["ANTIDOTE", 3],
        ["SUPER_POTION", 2],
        ["TM_CASE", 1],
        ["BERRY_POUCH", 1],
        ["BICYCLE", 1],
        ["ORAN_BERRY", 4],
        ["CHERI_BERRY", 2],
        ["TM26", 1],   # Ground (#314 EARTHQUAKE)
        ["TM03", 2],   # Water  (#291 WATER_PULSE)
        ["HM01", 1],   # Normal (#339 CUT, carries HM sticker)
        ["POKE_BALL", 10],
        ["GREAT_BALL", 5],
    ]
    return sb


def _export_and_boot_sav(sb: SaveBuilder, prefix: str) -> tuple[Game, Path, Path]:
    work = new_run_dir(prefix)
    seed_json = work / "seed.json"
    shared_sav = work / "shared.sav"
    sb.write(seed_json)
    subprocess.run(
        [str(BIN), "--load", str(seed_json), "--export-sav", str(shared_sav)],
        check=True,
        capture_output=True,
    )
    require(shared_sav.is_file() and shared_sav.stat().st_size == GBA_SAV_SIZE,
            f"expected 128 KiB .sav at {shared_sav}")
    g = Game(save_path=shared_sav, cwd=work, automatic_repels=False)
    g.wait("control_ready", 400)
    g.step(2)
    return g, work, shared_sav


def _close_run(g: Game | None, work: Path, cid: str | None = None):
    try:
        if g is not None:
            if cid and ARTIFACTS_DIR is not None:
                ARTIFACTS_DIR.mkdir(parents=True, exist_ok=True)
                g.cmd(cmd="capture_frame", path=str((ARTIFACTS_DIR / f"{cid}_final.png").resolve()))
            run_dir = getattr(g, "run_dir", None)
            prev_dirs = list(getattr(g, "previous_run_dirs", []) or [])
            g.close()
            for d in prev_dirs:
                shutil.rmtree(d, ignore_errors=True)
            if run_dir:
                shutil.rmtree(run_dir, ignore_errors=True)
    finally:
        shutil.rmtree(work, ignore_errors=True)


def _resolve_rom_for_mgba() -> Path | None:
    if MGBA_MODE == "off":
        return None
    rom = find_firered_rom()
    if not rom.is_file():
        if MGBA_MODE == "require":
            raise AssertionError(f"--mgba requested but BPRE v1.0 ROM is missing at {rom}")
        print(f"  [ROM-SKIP] local BPRE v1.0 ROM absent at {rom}; running deterministic headless .sav verification", flush=True)
        return None
    sha1 = hashlib.sha1(rom.read_bytes()).hexdigest()
    require(sha1 == BPRE_SHA1, f"expected BPRE v1.0 SHA1 {BPRE_SHA1}, got {sha1}")
    return rom


def _ensure_mgba_base() -> dict[str, Path] | None:
    global MGBA_BASE_CACHE
    rom = _resolve_rom_for_mgba()
    if rom is None:
        return None
    if MGBA_BASE_CACHE is not None and MGBA_BASE_CACHE["ss1"].is_file():
        return MGBA_BASE_CACHE

    mgba_bin = Path(ensure_mgba()).resolve()
    base_dir = new_run_dir("frlg-ui-mgba-base-")
    sb = _build_shared_ui_save_builder(bills_pc=True)
    seed_json = base_dir / "seed.json"
    sb.write(seed_json)
    rom_copy = base_dir / "rom.gba"
    rom_sav = base_dir / "rom.sav"
    base_ss1 = base_dir / "base.ss1"
    boot_report = base_dir / "boot_report.json"

    shutil.copyfile(rom, rom_copy)
    subprocess.run([str(BIN), "--load", str(seed_json), "--export-sav", str(rom_sav)], check=True, capture_output=True)

    lua_boot = f"""
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function tap(k, hold_n, gap_n)
  emu:addKey(k); frames(hold_n or 6); emu:clearKey(k); frames(gap_n or 24)
end
local function read8(a) return emu:read8(a) & 0xFF end
local function read16(a) return emu:read16(a) & 0xFFFF end
local function read32(a) return emu:read32(a) & 0xFFFFFFFF end
local function s16(v) if v >= 0x8000 then return v - 0x10000 end return v end

frames(2000)
tap(C.GBA_KEY.START, 8, 120)
tap(C.GBA_KEY.START, 8, 120)
tap(C.GBA_KEY.A, 8, 180)
tap(C.GBA_KEY.B, 8, 90)
frames(90)
tap(C.GBA_KEY.UP, 4, 18)

local sb1 = read32(0x03005008)
local sb2 = read32(0x0300500C)
local x = s16(read16(sb1 + 0x00))
local y = s16(read16(sb1 + 0x02))
local pcount = read8(0x02024029)
local key = read32(sb2 + 0xF20)
local money = (read32(sb1 + 0x290) ~ key) & 0xFFFFFFFF
assert(emu:saveStateFile({json.dumps(str(base_ss1))}), "saveStateFile failed")
local fh = assert(io.open({json.dumps(str(boot_report))}, "w"))
fh:write(string.format('{{"x":%d,"y":%d,"pcount":%d,"money":%u}}\\n', x, y, pcount, money))
fh:close()
"""
    lua_path = base_dir / "boot.lua"
    lua_path.write_text(lua_boot)
    proc = subprocess.run(
        [str(mgba_bin), str(rom_copy), str(lua_path)],
        cwd=base_dir,
        capture_output=True,
        text=True,
        timeout=180,
    )
    require(proc.returncode == 0 and boot_report.is_file(),
            f"mGBA shared .sav boot failed: rc={proc.returncode} stderr={proc.stderr[-400:]}")
    rep = json.loads(boot_report.read_text())
    require(
        (rep["x"], rep["y"]) == (11, 2) and rep["pcount"] == 6 and rep["money"] == 50000,
        f"unexpected mGBA CONTINUE state from shared .sav: {rep}",
    )
    MGBA_BASE_CACHE = {"dir": base_dir, "mgba": mgba_bin, "rom": rom_copy, "ss1": base_ss1}
    return MGBA_BASE_CACHE


def _run_mgba_probe(work: Path, lua_body: str) -> dict:
    base = _ensure_mgba_base()
    if base is None:
        return {"skipped": True}
    mgba_work = work / "mgba"
    mgba_work.mkdir(parents=True, exist_ok=True)
    rom_local = mgba_work / "rom.gba"
    sav_local = mgba_work / "rom.sav"
    shutil.copyfile(base["rom"], rom_local)
    shutil.copyfile(base["dir"] / "rom.sav", sav_local)
    out_json = mgba_work / "probe.json"

    header = f"""
local OUT_JSON = {json.dumps(str(out_json))}
local MGBA_DIR = {json.dumps(str(mgba_work))}
local BASE_SS1 = {json.dumps(str(base["ss1"]))}
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function tap(k, hold_n, gap_n)
  emu:addKey(k); frames(hold_n or 4); emu:clearKey(k); frames(gap_n or 18)
end
local function read8(a) return emu:read8(a) & 0xFF end
local function read16(a) return emu:read16(a) & 0xFFFF end
local function read32(a) return emu:read32(a) & 0xFFFFFFFF end
local SUBSTRUCT_ORDER = {{
  {{0,1,2,3}},{{0,1,3,2}},{{0,2,1,3}},{{0,3,1,2}},{{0,2,3,1}},{{0,3,2,1}},
  {{1,0,2,3}},{{1,0,3,2}},{{2,0,1,3}},{{3,0,1,2}},{{2,0,3,1}},{{3,0,2,1}},
  {{1,2,0,3}},{{1,3,0,2}},{{2,1,0,3}},{{3,1,0,2}},{{2,3,0,1}},{{3,2,0,1}},
  {{1,2,3,0}},{{1,3,2,0}},{{2,1,3,0}},{{3,1,2,0}},{{2,3,1,0}},{{3,2,1,0}},
}}
local function party_species(slot)
  local b = 0x02024284 + slot * 0x64
  local pid = read32(b)
  local growth = SUBSTRUCT_ORDER[(pid % 24) + 1][1] * 12
  local key = (pid ~ read32(b + 4)) & 0xFFFF
  return read16(b + 0x20 + growth) ~ key
end
local function bgm_volx()
  local tr = read32(0x03007300 + 0x2C)
  if tr >= 0x02000000 and tr < 0x03008000 then return read8(tr + 0x13) end
  return 64
end
assert(emu:loadStateFile(BASE_SS1), "loadStateFile failed")
"""
    lua_file = mgba_work / "probe.lua"
    lua_file.write_text(header + "\n" + lua_body + "\n")
    proc = subprocess.run(
        [str(base["mgba"]), str(rom_local), str(lua_file)],
        cwd=mgba_work,
        capture_output=True,
        text=True,
        timeout=180,
    )
    require(proc.returncode == 0 and out_json.is_file(),
            f"mGBA UI probe failed: rc={proc.returncode} stdout={proc.stdout[-300:]} stderr={proc.stderr[-300:]}")
    data = json.loads(out_json.read_text())
    data["dir"] = mgba_work
    data["skipped"] = False
    return data


# ── Case 1: PC Storage (`ui01-pc_storage`) ───────────────────────────────────

@case("ui01-pc_storage",
      "Someone's/Bill's PC Move Pokémon box scroll, grab/place, Summary sub-page, & Move Items")
def ui01_pc_storage():
    # 0. Verify SOMEONE'S PC label when FLAG_SYS_NOT_SOMEONES_PC is unset over .sav
    sb_some = _build_shared_ui_save_builder(bills_pc=False)
    g0, w0, _ = _export_and_boot_sav(sb_some, "frlg-ui01a-")
    try:
        mc0, _ = open_center_pc(g0)
        require(mc0["items"][0] == "SOMEONE'S PC", f"expected SOMEONE'S PC before meeting Bill, got {mc0}")
        logoff_center_pc(g0)
    finally:
        _close_run(g0, w0)

    # 1. Full Bill's PC flow over shared 128 KiB .sav
    sb = _build_shared_ui_save_builder(bills_pc=True)
    g, work, _ = _export_and_boot_sav(sb, "frlg-ui01-")
    try:
        seen = g.st()["sfx_total"]
        mc, _ = open_center_pc(g)
        require(mc["items"][0] == "BILL'S PC", f"expected BILL'S PC with flag set, got {mc}")
        enter_storage_option(g, 2)  # MOVE POKéMON
        ev_open, seen = _new_sfx(g, seen)
        require(any(e["name"] == "SE_PC_ON" for e in ev_open), f"expected SE_PC_ON opening PC: {ev_open}")
        f_box1 = _capture_png(g, work / "port_pc_box1.png")

        # Box scroll BOX 1 (0) -> BOX 2 (1) -> BOX 1 (0)
        scroll_to_box(g, 1, prefer_dir="right")
        f_box2 = _capture_png(g, work / "port_pc_box2.png")
        box_diff, _ = diff_px(f_box1, f_box2)
        require(box_diff > 500, f"BOX 1 vs BOX 2 wallpaper/title must differ visually, got {box_diff}px")

        # Grab BULBASAUR from BOX 1 slot 0 -> Place into BOX 2 slot 4
        scroll_to_box(g, 0, prefer_dir="left")
        select_box_slot(g, 0, 0)
        storage_popup_action(g, 3, "BULBASAUR")  # 3 = Move
        ps = idle_storage(g)
        require((ps.get("held") or {}).get("species") == "BULBASAUR", f"expected BULBASAUR in hand: {ps}")
        select_box_slot(g, 1, 4)
        storage_popup_action(g, 5, "BULBASAUR")  # 5 = Place
        ps = idle_storage(g)
        require(ps.get("held") is None and g.st()["boxed"][1] == 2, f"expected 2 mons in BOX 2: {g.st()['boxed']}")

        # Open PC Storage SUMMARY sub-page (action 6) on placed BULBASAUR & flip Info -> Skills -> Moves -> B
        storage_popup_action(g, 6, "BULBASAUR")  # 6 = Summary
        _wait_for(g, lambda s: (s.get("pc_storage") or {}).get("task") == "Summary(18)", "PC Summary ready")
        g.step(64)  # Wait for CB2_SetUpPSS + BeginNormalPaletteFade to finish
        f_pcsum0 = _capture_png(g, work / "port_pc_sum_info.png")
        g.tap("right", gap=26)
        f_pcsum1 = _capture_png(g, work / "port_pc_sum_skills.png")
        g.tap("right", gap=26)
        f_pcsum2 = _capture_png(g, work / "port_pc_sum_moves.png")
        require(diff_px(f_pcsum0, f_pcsum1)[0] > 400 and diff_px(f_pcsum1, f_pcsum2)[0] > 400,
                "PC Summary sub-pages (Info/Skills/Moves) must render distinct layouts")
        g.tap("b", gap=10)
        idle_storage(g)

        # Exit to root -> MOVE ITEMS (option 3): Take MYSTIC_WATER from SQUIRTLE (slot 2) & Give to CHARMANDER (slot 1)
        exit_storage_to_root(g)
        enter_storage_option(g, 3)
        select_box_slot(g, 0, 2)
        storage_popup_action(g, 12, "MYSTIC")  # 12 = Take
        ps_it = idle_storage(g)
        require((ps_it.get("move_items") or {}).get("active_moving") is True, "MYSTIC_WATER should be held by cursor")
        select_box_slot(g, 0, 1)
        storage_popup_action(g, 13, "MYSTIC")  # 13 = Give
        _wait_for(g, lambda s: "is now held." in ((s.get("pc_storage") or {}).get("message") or ""), "ItemIsHeld")
        g.tap("a", gap=3)
        idle_storage(g)
        f_items = _capture_png(g, work / "port_pc_items.png")
        require(len(_region_unique_colors(f_items, 80, 16, 232, 144)) >= 8, "PC Move Items box view must have rich palette")

        seen = g.st()["sfx_total"]
        close_storage_all(g)
        ev_close, _ = _new_sfx(g, seen)
        require(any(e["name"] == "SE_PC_OFF" for e in ev_close), f"expected SE_PC_OFF on PC logoff: {ev_close}")

        # Co-run retail BPRE v1.0 in mGBA on the identical .sav when present
        probe = _run_mgba_probe(work, """
tap(C.GBA_KEY.A, 6, 48)
tap(C.GBA_KEY.A, 6, 48)
tap(C.GBA_KEY.A, 6, 65)
tap(C.GBA_KEY.A, 6, 48)
tap(C.GBA_KEY.DOWN, 4, 18)
tap(C.GBA_KEY.DOWN, 4, 18)
tap(C.GBA_KEY.A, 6, 120)
emu:screenshot(MGBA_DIR .. "/rom_pc_box1.png")
local dispcnt1 = read16(0x04000000)
tap(C.GBA_KEY.UP, 4, 18)
tap(C.GBA_KEY.RIGHT, 4, 65)
emu:screenshot(MGBA_DIR .. "/rom_pc_box2.png")
local fh = assert(io.open(OUT_JSON, "w"))
fh:write(string.format('{"dispcnt":%d}\\n', dispcnt1))
fh:close()
""")
        if not probe["skipped"]:
            rom_b1 = vo.load(probe["dir"] / "rom_pc_box1.png")
            rom_b2 = vo.load(probe["dir"] / "rom_pc_box2.png")
            require((probe["dispcnt"] & 0x1F00) != 0 and diff_px(rom_b1, rom_b2)[0] > 500,
                    "mGBA PC Storage BOX 1 -> BOX 2 scroll must update BG/OBJ planes")
    finally:
        _close_run(g, work, "ui01")


# ── Case 2: Pokédex (`ui02-pokedex`) ─────────────────────────────────────────

@case("ui02-pokedex",
      "Pokédex TOC (128/256 BGM) -> Numerical list -> Mon page (cry/footprint) -> Area -> close BGM restore")
def ui02_pokedex():
    sb = _build_shared_ui_save_builder()
    g, work, _ = _export_and_boot_sav(sb, "frlg-ui02-")
    try:
        require(g.st()["help_audio"]["bgm_volume"] == 256, "overworld BGM volume starts at 256")
        _open_start_root(g)
        g.menu_action_to("POKéDEX")
        g.tap("a", gap=8)
        for _ in range(120):
            pd = _dex_screen(g)
            if pd.get("main") == "Top" and pd.get("input_ready"):
                break
            g.step(2)
        require(_dex_screen(g).get("main") == "Top" and g.st()["help_audio"]["bgm_volume"] == 128,
                f"Pokédex TOC must duck BGM to 128/256: {g.st()['help_audio']}")
        f_toc = _capture_png(g, work / "port_dex_toc.png")

        while _dex_top_cursor(_dex_screen(g)) < 1:
            g.tap("down", gap=4)
        g.tap("a", gap=8)
        for _ in range(100):
            pd = _dex_screen(g)
            if pd.get("main") == "Numerical" and pd.get("input_ready"):
                break
            g.step(2)
        f_num = _capture_png(g, work / "port_dex_num.png")
        require(diff_px(f_toc, f_num)[0] > 2000, "TOC and Numerical list must render distinct screens")

        # Open #001 BULBASAUR Mon entry -> verify CryNoDuckingRs (vol=125, BGM stays 128) + footprint pixels
        seen = g.st()["sfx_total"]
        g.tap("a", gap=8)
        mon_events: list[dict] = []
        for _ in range(120):
            g.step(2)
            ev, seen = _new_sfx(g, seen)
            mon_events.extend(ev)
            require(g.st()["help_audio"]["bgm_volume"] == 128, "Mon entry cry must preserve 128/256 BGM volume")
            pd = _dex_screen(g)
            if pd.get("main") == "Mon" and pd.get("input_ready"):
                break
        require(any(e.get("name") == "BULBASAUR" and e.get("volume") == 125 for e in mon_events),
                f"expected BULBASAUR CryNoDuckingRs vol=125: {mon_events}")
        f_mon = _capture_png(g, work / "port_dex_mon.png")
        # Footprint & front pic regions must contain non-uniform ink/sprite colors
        require(len(_region_unique_colors(f_mon, 8, 24, 88, 96)) >= 4, "Mon front pic must render multi-color sprite")
        require(len(_region_unique_colors(f_mon, 96, 64, 144, 104)) >= 2, "Mon footprint/stats region must render ink")

        # Open AREA screen (`A` on Mon page -> `main == "Mon"` and `state == 9`)
        g.tap("a", gap=12)
        for _ in range(100):
            pd = _dex_screen(g)
            if pd.get("main") == "Mon" and pd.get("state") == 9 and pd.get("input_ready"):
                break
            g.step(2)
        require(_dex_screen(g).get("state") == 9, f"expected Area page (state==9), got {_dex_screen(g)}")
        f_area = _capture_png(g, work / "port_dex_area.png")
        require(diff_px(f_mon, f_area)[0] > 3000 and len(_region_unique_colors(f_area, 40, 24, 210, 140)) >= 6,
                "Pokédex AREA page must render Kanto Town Map palette")

        _close_start_to_overworld(g)
        require(g.st()["help_audio"]["bgm_volume"] == 256 and not g.st()["help_audio"]["volume_reduction_disabled"],
                f"closing Pokédex must restore 256/256 BGM volume: {g.st()['help_audio']}")

        probe = _run_mgba_probe(work, """
local vol_before = bgm_volx()
tap(C.GBA_KEY.START, 6, 30)
tap(C.GBA_KEY.A, 6, 90)
local vol_dex = bgm_volx()
emu:screenshot(MGBA_DIR .. "/rom_dex_toc.png")
tap(C.GBA_KEY.DOWN, 4, 16)
tap(C.GBA_KEY.A, 6, 60)
emu:screenshot(MGBA_DIR .. "/rom_dex_num.png")
tap(C.GBA_KEY.A, 6, 80)
local vol_mon = bgm_volx()
emu:screenshot(MGBA_DIR .. "/rom_dex_mon.png")
tap(C.GBA_KEY.A, 6, 60)
emu:screenshot(MGBA_DIR .. "/rom_dex_area.png")
tap(C.GBA_KEY.B, 6, 50)
tap(C.GBA_KEY.B, 6, 50)
tap(C.GBA_KEY.B, 6, 50)
tap(C.GBA_KEY.B, 6, 70)
tap(C.GBA_KEY.B, 6, 30)
local vol_after = bgm_volx()
local fh = assert(io.open(OUT_JSON, "w"))
fh:write(string.format('{"vol_before":%d,"vol_dex":%d,"vol_mon":%d,"vol_after":%d}\\n',
  vol_before, vol_dex, vol_mon, vol_after))
fh:close()
""")
        if not probe["skipped"]:
            require(
                probe["vol_before"] == 64 and probe["vol_dex"] == 32
                and probe["vol_mon"] == 32 and probe["vol_after"] == 64,
                f"mGBA Pokédex BGM volX expected 64->32->32->64, got {probe}",
            )
    finally:
        _close_run(g, work, "ui02")


# ── Case 3: Pokémon Summary (`ui03-summary`) ─────────────────────────────────

@case("ui03-summary",
      "Summary Info -> Skills -> Known Moves detail cursor -> Up/Down mon switch -> close")
def ui03_summary():
    sb = _build_shared_ui_save_builder()
    g, work, _ = _export_and_boot_sav(sb, "frlg-ui03-")
    try:
        seen = g.st()["sfx_total"]
        _open_party_summary(g, slot=0)
        ev0, seen = _new_sfx(g, seen)
        require(any(e.get("source") == "cry" and e.get("name") == "PIKACHU" for e in ev0),
                f"Summary open must play PIKACHU cry: {ev0}")
        require(g.st()["menu"]["summary_page"] == "info", "Summary must open on info")
        f_info = _capture_png(g, work / "port_sum_info.png")

        g.tap("right", gap=26)
        require(g.st()["menu"]["summary_page"] == "skills", "expected skills page")
        f_skills = _capture_png(g, work / "port_sum_skills.png")

        g.tap("right", gap=26)
        require(g.st()["menu"]["summary_page"] == "moves", "expected moves page")
        f_moves = _capture_png(g, work / "port_sum_moves.png")
        require(diff_px(f_info, f_skills)[0] > 800 and diff_px(f_skills, f_moves)[0] > 800,
                "Summary Info/Skills/Moves pages must render distinct right-hand panes")

        # Enter Known Moves detail cursor (`A`) & traverse move rows 0 -> 1 -> 2
        g.tap("a", gap=20)
        _wait_for(
            g,
            lambda s: (s.get("menu") or {}).get("summary_page") == "moves_info"
            and not (s.get("menu") or {}).get("summary_details_transition"),
            "Summary moves_info ready",
        )
        require(g.st()["menu"]["summary_cursor"] == 0, "detail cursor starts on move 0")
        f_det0 = _capture_png(g, work / "port_sum_det0.png")
        seen = g.st()["sfx_total"]
        g.tap("down", gap=8)
        ev_d1, seen = _new_sfx(g, seen)
        require(g.st()["menu"]["summary_cursor"] == 1 and any(e["name"] == "SE_SELECT" for e in ev_d1),
                "Down in moves_info must advance cursor to 1 with SE_SELECT")
        f_det1 = _capture_png(g, work / "port_sum_det1.png")
        require(diff_px(f_det0, f_det1)[0] > 100, "moving Known Moves detail cursor must update description/power/acc")
        g.tap("down", gap=8)
        require(g.st()["menu"]["summary_cursor"] == 2, "expected move cursor 2")

        # B exits detail cursor back to moves page -> Down switches to BULBASAUR -> Up switches back to PIKACHU
        g.tap("b", gap=20)
        _wait_for(
            g,
            lambda s: (s.get("menu") or {}).get("summary_page") == "moves"
            and not (s.get("menu") or {}).get("summary_details_transition"),
            "Summary moves back",
        )
        seen = g.st()["sfx_total"]
        g.tap("down", gap=20)
        _wait_for(g, lambda s: not (s.get("menu") or {}).get("summary_flow"), "Summary Down switch")
        ev_sw1, seen = _new_sfx(g, seen)
        require(
            g.st()["menu"]["party_cursor"] == 1
            and g.st()["menu"]["summary_page"] == "moves"
            and any(e.get("source") == "cry" and e.get("name") == "BULBASAUR" for e in ev_sw1),
            f"Down on moves page must switch to BULBASAUR keeping moves page: {g.st()['menu']}",
        )
        g.tap("up", gap=20)
        _wait_for(g, lambda s: not (s.get("menu") or {}).get("summary_flow"), "Summary Up switch")
        ev_sw2, _ = _new_sfx(g, seen)
        require(
            g.st()["menu"]["party_cursor"] == 0
            and any(e.get("source") == "cry" and e.get("name") == "PIKACHU" for e in ev_sw2),
            "Up on moves page must switch back to PIKACHU",
        )

        _close_start_to_overworld(g)
        require(g.st()["mode"] == "overworld", "expected clean return to overworld")

        probe = _run_mgba_probe(work, """
tap(C.GBA_KEY.START, 6, 30)
tap(C.GBA_KEY.DOWN, 4, 16)
tap(C.GBA_KEY.A, 6, 80)
tap(C.GBA_KEY.A, 6, 24)
tap(C.GBA_KEY.A, 6, 75)
local duck_on_open = read8(0x02037ED0)
emu:screenshot(MGBA_DIR .. "/rom_sum_info.png")
tap(C.GBA_KEY.RIGHT, 6, 36)
emu:screenshot(MGBA_DIR .. "/rom_sum_skills.png")
tap(C.GBA_KEY.RIGHT, 6, 36)
emu:screenshot(MGBA_DIR .. "/rom_sum_moves.png")
tap(C.GBA_KEY.A, 6, 30)
emu:screenshot(MGBA_DIR .. "/rom_sum_det0.png")
tap(C.GBA_KEY.DOWN, 4, 18)
emu:screenshot(MGBA_DIR .. "/rom_sum_det1.png")
tap(C.GBA_KEY.B, 6, 30)
tap(C.GBA_KEY.DOWN, 4, 40)
local duck_on_switch = read8(0x02037ED0)
local fh = assert(io.open(OUT_JSON, "w"))
fh:write(string.format('{"duck_open":%d,"duck_switch":%d}\\n', duck_on_open, duck_on_switch))
fh:close()
""")
        if not probe["skipped"]:
            rom_i = vo.load(probe["dir"] / "rom_sum_info.png")
            rom_s = vo.load(probe["dir"] / "rom_sum_skills.png")
            rom_m = vo.load(probe["dir"] / "rom_sum_moves.png")
            require(
                diff_px(rom_i, rom_s)[0] > 800 and diff_px(rom_s, rom_m)[0] > 800,
                "mGBA Summary Info/Skills/Moves pages must flip cleanly",
            )
    finally:
        _close_run(g, work, "ui03")


# ── Case 4: Party Menu (`ui04-party_menu`) ───────────────────────────────────

@case("ui04-party_menu",
      "6-slot + CANCEL cursor traversal, Move to where? + Switch 8px/frame slide animation, & B cancel")
def ui04_party_menu():
    sb = _build_shared_ui_save_builder()
    g, work, _ = _export_and_boot_sav(sb, "frlg-ui04-")
    try:
        _open_start_root(g)
        g.menu_action_to("POKéMON")
        g.tap("a", gap=8)
        _wait_for(
            g,
            lambda s: (s.get("menu") or {}).get("state") == "party"
            and not (s.get("menu") or {}).get("entry")
            and not (s.get("menu") or {}).get("locked"),
            "Party menu open",
        )
        f_slot0 = _capture_png(g, work / "port_party_s0.png")

        # 1. Traverse all 6 party slots + CANCEL (0 -> 1 -> 2 -> 3 -> 4 -> 5 -> 7 -> 0)
        expected_seq = [1, 2, 3, 4, 5, 7, 0]
        for target in expected_seq:
            seen = g.st()["sfx_total"]
            g.tap("down", gap=4)
            ev, _ = _new_sfx(g, seen)
            cur = g.st()["menu"]["party_cursor"]
            require(
                cur == target and any(e["name"] == "SE_SELECT" for e in ev),
                f"expected party_cursor={target} with SE_SELECT, got cur={cur} ev={ev}",
            )
            if target == 7:
                f_cancel = _capture_png(g, work / "port_party_cancel.png")
                require(_region_diff_px(f_slot0, f_cancel, 184, 128, 240, 160) > 40,
                        "highlighting CANCEL must swap button palette & open Pokéball sprite")

        # 2. Select slot 0 (PIKACHU) -> SWITCH -> verify "Move to where?" + party_grab==0
        g.tap("a", gap=4)
        _wait_for(g, lambda s: (s.get("menu") or {}).get("state") == "other", "MonMenu")
        g.tap("down", gap=3)  # SUMMARY (0) -> SWITCH (1)
        g.tap("a", gap=4)
        require(
            g.st()["menu"]["state"] == "party" and g.st()["menu"].get("party_grab") == 0,
            f"expected party_grab==0 after SWITCH, got {g.st()['menu']}",
        )
        f_grab = _capture_png(g, work / "port_party_grab.png")
        require(_region_diff_px(f_slot0, f_grab, 0, 128, 184, 160) > 60,
                "SWITCH must update bottom message window to 'Move to where?'")

        # 3. Move cursor to slot 2 (CHARMANDER), press A, and step frame-by-frame through PartySlide!
        g.tap("down", gap=3)
        g.tap("down", gap=3)
        require(g.st()["menu"]["party_cursor"] == 2, f"expected cursor on slot 2, got {g.st()['menu']['party_cursor']}")
        g.cmd(cmd="input_frame", buttons=["a"])
        slide0 = g.st()["menu"].get("party_slide")
        require(
            slide0 is not None and slide0["from"] == 0 and slide0["to"] == 2
            and slide0["offsets"][0] < 0 and slide0["offsets"][2] > 0,
            f"expected active PartySlide with slot 0 sliding left & slot 2 sliding right: {slide0}",
        )

        slide_frames = 1
        saw_onscreen = False
        f_mid = None
        for step_idx in range(80):
            g.step(1)
            sl = g.st()["menu"].get("party_slide")
            if sl is None:
                break
            slide_frames += 1
            if step_idx == 9:
                f_mid = _capture_png(g, work / "port_party_slide_mid.png")
            if sl.get("onscreen"):
                saw_onscreen = True
        require(40 <= slide_frames <= 48 and saw_onscreen and f_mid is not None,
                f"expected ~44-frame offscreen->onscreen PartySlide, got frames={slide_frames} onscreen={saw_onscreen}")

        f_swapped = _capture_png(g, work / "port_party_swapped.png")
        require(
            diff_px(f_mid, f_swapped)[0] > 1500 and diff_px(f_slot0, f_swapped)[0] > 400,
            "mid-slide Party frame must visibly shift slot boxes before settling into swapped layout",
        )
        require(
            [m["sp"] for m in g.st()["party"]] == ["CHARMANDER", "BULBASAUR", "PIKACHU", "SQUIRTLE", "PIDGEY", "EEVEE"]
            and g.st()["menu"]["party_cursor"] == 0,
            f"unexpected post-SWITCH party order or cursor: {g.st()['party']}",
        )

        # 4. Open SWITCH again, move cursor to slot 1, press B to cancel without reordering, then exit
        g.tap("a", gap=4)
        g.tap("down", gap=3)
        g.tap("a", gap=4)
        g.tap("down", gap=3)
        require(g.st()["menu"].get("party_grab") == 0 and g.st()["menu"]["party_cursor"] == 1, "grab active at slot 1")
        g.tap("b", gap=4)
        require(
            g.st()["menu"].get("party_grab") is None
            and g.st()["menu"]["party_cursor"] == 0
            and g.st()["party"][0]["sp"] == "CHARMANDER",
            f"B during SWITCH must cancel without reordering and restore source slot 0: {g.st()['menu']}",
        )
        _close_start_to_overworld(g)

        probe = _run_mgba_probe(work, """
tap(C.GBA_KEY.START, 6, 30)
tap(C.GBA_KEY.DOWN, 4, 16)
tap(C.GBA_KEY.A, 6, 80)
local sp0_before = party_species(0)
local sp2_before = party_species(2)
emu:screenshot(MGBA_DIR .. "/rom_party_before.png")
tap(C.GBA_KEY.A, 6, 20)
tap(C.GBA_KEY.DOWN, 4, 14)
tap(C.GBA_KEY.A, 6, 20)
emu:screenshot(MGBA_DIR .. "/rom_party_grab.png")
tap(C.GBA_KEY.DOWN, 4, 14)
tap(C.GBA_KEY.DOWN, 4, 14)
emu:addKey(C.GBA_KEY.A); frames(2); emu:clearKey(C.GBA_KEY.A)
frames(10)
emu:screenshot(MGBA_DIR .. "/rom_party_slide_mid.png")
frames(50)
emu:screenshot(MGBA_DIR .. "/rom_party_after.png")
local sp0_after = party_species(0)
local sp2_after = party_species(2)
local fh = assert(io.open(OUT_JSON, "w"))
fh:write(string.format('{"sp0_before":%d,"sp2_before":%d,"sp0_after":%d,"sp2_after":%d}\\n',
  sp0_before, sp2_before, sp0_after, sp2_after))
fh:close()
""")
        if not probe["skipped"]:
            rom_mid = vo.load(probe["dir"] / "rom_party_slide_mid.png")
            rom_aft = vo.load(probe["dir"] / "rom_party_after.png")
            require(
                probe["sp0_before"] == 25 and probe["sp2_before"] == 4
                and probe["sp0_after"] == 4 and probe["sp2_after"] == 25
                and diff_px(rom_mid, rom_aft)[0] > 1500,
                f"mGBA Party SWITCH must slide slots and swap Pikachu(25)<->Charmander(4): {probe}",
            )
    finally:
        _close_run(g, work, "ui04")


# ── Case 5: Bag, Berry Pouch & TM Case (`ui05-bag_pouch_tm`) ─────────────────

@case("ui05-bag_pouch_tm",
      "Bag pocket switch tilt/WIN0 circle, Berry Pouch open/scroll, & TM Case disc palette/sticker")
def ui05_bag_pouch_tm():
    sb = _build_shared_ui_save_builder()
    g, work, _ = _export_and_boot_sav(sb, "frlg-ui05-")
    try:
        h0 = _open_field_bag_ready(g)
        require(h0["bag_pocket"] == 0, "Bag opens on ITEMS pocket (0)")
        f_items = _capture_png(g, work / "port_bag_items.png")

        # Step Right frame-by-frame to capture the live pocket-switch tilt / WIN0 circle transition!
        seen = g.st()["sfx_total"]
        g.cmd(cmd="input_frame", buttons=["right"])
        g.step(4)
        f_switch_mid = _capture_png(g, work / "port_bag_switch_mid.png")
        _open_field_bag_ready(g)
        ev_sw, _ = _new_sfx(g, seen)
        f_key = _capture_png(g, work / "port_bag_key.png")
        require(
            any(e["name"] == "SE_BAG_POCKET" for e in ev_sw)
            and diff_px(f_items, f_switch_mid)[0] > 400
            and diff_px(f_switch_mid, f_key)[0] > 400,
            f"Bag pocket switch must play SE_BAG_POCKET and render intermediate WIN0/tilt transition: {ev_sw}",
        )

        # Switch to POKE BALLS (2) and back to KEY ITEMS (1)
        _bag_pocket_switch(g, 2)
        f_balls = _capture_png(g, work / "port_bag_balls.png")
        require(diff_px(f_key, f_balls)[0] > 800, "POKE BALLS pocket must update list & bag art")
        _bag_pocket_switch(g, 1)

        # Open BERRY_POUCH -> scroll ORAN_BERRY -> CHERI_BERRY -> B return to Bag
        pouch = _open_pouch_from_bag(g)
        require(pouch["stage"] == "List", f"expected Berry Pouch List, got {pouch}")
        f_pouch0 = _capture_png(g, work / "port_pouch0.png")
        g.tap("down", gap=4)
        f_pouch1 = _capture_png(g, work / "port_pouch1.png")
        require(diff_px(f_pouch0, f_pouch1)[0] > 80, "scrolling Berry Pouch must update berry icon & cursor")
        g.tap("b", gap=8)
        _open_field_bag_ready(g)

        # Open TM_CASE -> sorted rows: HM01 (339, Normal + HM sticker), TM03 (291, Water), TM26 (314, Ground)
        leaf = _open_tm_case_from_bag(g)
        require(leaf["rows"] == [[339, 1], [291, 2], [314, 1]],
                f"expected sorted [HM01, TM03x2, TM26], got {leaf['rows']}")
        f_hm01 = _capture_png(g, work / "port_tm_hm01.png")
        g.tap("down", gap=5)
        f_tm03 = _capture_png(g, work / "port_tm_tm03.png")
        g.tap("down", gap=5)
        f_tm26 = _capture_png(g, work / "port_tm_tm26.png")

        # Verify TM Case disc sprite area (left pane disc/case preview x=8..72, y=32..112) swaps type palette & HM sticker!
        disc_hm01_vs_tm03 = _region_diff_px(f_hm01, f_tm03, 8, 32, 72, 112)
        disc_tm03_vs_tm26 = _region_diff_px(f_tm03, f_tm26, 8, 32, 72, 112)
        require(
            disc_hm01_vs_tm03 > 40 and disc_tm03_vs_tm26 > 40,
            f"TM Case disc palette/HM sticker must change across HM01(Normal)->TM03(Water)->TM26(Ground): "
            f"{disc_hm01_vs_tm03}px, {disc_tm03_vs_tm26}px",
        )

        # Clean return TM_CASE -> BAG -> START -> overworld
        _close_menus_to_overworld(g)
        require(g.st()["mode"] == "overworld", "expected clean return from TM Case -> Bag -> Overworld")

        probe = _run_mgba_probe(work, """
tap(C.GBA_KEY.START, 6, 30)
tap(C.GBA_KEY.DOWN, 4, 14)
tap(C.GBA_KEY.DOWN, 4, 14)
tap(C.GBA_KEY.A, 6, 65)
emu:screenshot(MGBA_DIR .. "/rom_bag_items.png")
emu:addKey(C.GBA_KEY.RIGHT); frames(2); emu:clearKey(C.GBA_KEY.RIGHT)
local saw_win0 = 0
for _ = 1, 18 do
  emu:runFrame()
  if read16(0x04000040) ~= 0 or read16(0x04000044) ~= 0 then saw_win0 = 1 end
end
frames(15)
emu:screenshot(MGBA_DIR .. "/rom_bag_key.png")
-- Open TM_CASE (row 0 in Key Items) -> OPEN -> inspect HM01 -> TM03 -> TM26 OBJ palette checksum
tap(C.GBA_KEY.A, 6, 24)
tap(C.GBA_KEY.A, 6, 75)
local function obj_pal_hash()
  local h = 0
  for off = 0, 510, 2 do h = ((h * 33) + read16(0x05000200 + off)) & 0xFFFFFFFF end
  return h
end
local pal_hm01 = obj_pal_hash()
emu:screenshot(MGBA_DIR .. "/rom_tm_hm01.png")
tap(C.GBA_KEY.DOWN, 4, 18)
local pal_tm03 = obj_pal_hash()
emu:screenshot(MGBA_DIR .. "/rom_tm_tm03.png")
tap(C.GBA_KEY.DOWN, 4, 18)
local pal_tm26 = obj_pal_hash()
emu:screenshot(MGBA_DIR .. "/rom_tm_tm26.png")
local fh = assert(io.open(OUT_JSON, "w"))
fh:write(string.format('{"saw_win0":%d,"pal_hm01":%u,"pal_tm03":%u,"pal_tm26":%u}\\n',
  saw_win0, pal_hm01, pal_tm03, pal_tm26))
fh:close()
""")
        if not probe["skipped"]:
            require(
                probe["pal_hm01"] != probe["pal_tm03"] and probe["pal_tm03"] != probe["pal_tm26"],
                f"mGBA TM Case OBJ disc palettes must differ across HM01/TM03/TM26: {probe}",
            )
    finally:
        _close_run(g, work, "ui05")


def run_selected(only_csv: str | None) -> tuple[int, int]:
    wanted = None
    if only_csv:
        wanted = {tok.strip() for tok in only_csv.split(",") if tok.strip()}

    passed = 0
    failed = 0
    for cid, desc, fn in CASES:
        short = cid.split("-", 1)[0]
        tail = cid.split("-", 1)[1] if "-" in cid else cid
        if wanted is not None and cid not in wanted and short not in wanted and tail not in wanted:
            continue
        t0 = time.monotonic()
        try:
            fn()
            dt = time.monotonic() - t0
            print(f"[PASS] {cid} ({dt:.2f}s) — {desc}", flush=True)
            passed += 1
        except Exception as exc:
            dt = time.monotonic() - t0
            print(f"[FAIL] {cid} ({dt:.2f}s) — {exc}", flush=True)
            failed += 1
    return passed, failed


def main() -> int:
    global ARTIFACTS_DIR, MGBA_MODE
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--list", action="store_true", help="list all UI differential cases")
    ap.add_argument("--only", type=str, default=None, help="comma-separated case IDs (e.g. ui01,ui04 or pc_storage)")
    mgba_grp = ap.add_mutually_exclusive_group()
    mgba_grp.add_argument("--mgba", action="store_true", help="require retail BPRE v1.0 mGBA co-run")
    mgba_grp.add_argument("--no-mgba", action="store_true", help="run deterministic headless .sav verification only")
    ap.add_argument("--artifacts", type=Path, default=None, help="optional directory for end-of-case screenshots")
    args = ap.parse_args()

    if args.list:
        for cid, desc, _ in CASES:
            print(f"{cid}\t{desc}")
        return 0

    ARTIFACTS_DIR = args.artifacts
    MGBA_MODE = "require" if args.mgba else ("off" if args.no_mgba else "auto")

    ensure_binary()
    t0 = time.monotonic()
    try:
        passed, failed = run_selected(args.only)
    finally:
        if MGBA_BASE_CACHE is not None:
            shutil.rmtree(MGBA_BASE_CACHE["dir"], ignore_errors=True)
    total = passed + failed
    print(f"\nui_screens_differential: {passed}/{total} PASS, {failed} FAIL ({time.monotonic() - t0:.1f}s)", flush=True)
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
