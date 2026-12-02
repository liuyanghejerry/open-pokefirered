#!/usr/bin/env python3
"""Dedicated FireRed (BPRE v1.0) Native 128 KiB GBA `.sav` Flash SRAM Bidirectional
Interoperability & Live Headless mGBA Cross-Runtime Suite (`gsav01`–`gsav10`).

Covers `pret/pokefirered` (`src/save.c`, `src/load_save.c`, `src/pokemon.c`, `include/global.h`):
  gsav01  Import real retail `.sav` (`1636 - Pokemon Fire Red (U)(Squirrels).sav`) into `firered-app` live overworld & re-export
  gsav02  Dual-slot (`0..13` vs `14..27`) counter wear-leveling, rotated sector ring `(id + shift) % 14`, & corrupt active-slot fallback
  gsav03  6-mon Party + 14 PC Boxes (sparse slots, Hoenn internal IDs `277..411`, Eggs, Shiny PID, Ribbons, Fateful `DEOXYS`, Pokérus, PP Ups)
  gsav04  Arbitrary `encryptionKey` XOR roundtrip across `money`, `coins`, `berry_powder`, `game_stats`, 5 Bag pockets (+ holes), & unencrypted `pc_items`
  gsav05  Pokédex 3-way `seen` mirror (`SB2.seen == SB1.seen1 == SB1.seen2`), `owned`, `unown`/`spinda` PIDs, & `0xDA`/`0xB9` National Dex magic
  gsav06  Hall of Fame sectors `28..29` (`50 × 120 = 6000 B`, special `0xFF4` footer) & Trainer Tower best clear times (`^ key`)
  gsav07  Route 5 Daycare + Four Island Breeding Daycare (`2` parents + `offspringPersonality` + `stepCounter`) + Roamer + Fame Checker + Enigma Berry
  gsav08  CLI `--import-sav`, `--export-sav`, `--load <in.sav>`, and `--save <out.sav>` end-to-end workflow
  gsav09  Live mGBA <- `firered-app`: export `.sav` from `firered-app`, boot retail BPRE v1.0 ROM in headless mGBA, `CONTINUE`, walk & in-game `SAVE`
  gsav10  Live mGBA -> `firered-app`: load the `.sav` written by retail BPRE inside mGBA back into `firered-app` & verify walked pos, stats, party & bag
"""

from __future__ import annotations

import argparse
import json
import os
import shutil
import struct
import subprocess
import sys
import time
from pathlib import Path

os.environ.setdefault("SDL_AUDIODRIVER", "dummy")

SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

from frlg import BIN, ROOT, Game, ensure_binary, ensure_mgba, new_run_dir, require
from save_builder import SaveBuilder

ROM = (
    Path(os.environ["FIRERED_ROM"])
    if "FIRERED_ROM" in os.environ
    else (ROOT.parent / "assets" / "Pokemon - Fire Red.GBA")
)
RETAIL_SAV = ROOT / "assets" / "1636 - Pokemon Fire Red (U)(Squirrels).sav"
GBA_SAV_SIZE = 131_072
SECTOR_SIZE = 4096
SECTOR_SIGNATURE = 0x08012025
SECTOR_SIZES = [
    0x0F24,
    0x0F80, 0x0F80, 0x0F80, 0x0EE8,
    0x0F80, 0x0F80, 0x0F80, 0x0F80, 0x0F80, 0x0F80, 0x0F80, 0x0F80, 0x07D0,
]

ARTIFACTS_DIR: Path | None = None
CASES: list[tuple[str, str, callable]] = []
SHARED_MGBA_SAV: Path | None = None
SHARED_MGBA_POS: tuple[int, int] | None = None


def case(cid: str, desc: str):
    def _wrap(fn):
        CASES.append((cid, desc, fn))
        return fn
    return _wrap


def _sector_checksum(payload: bytes) -> int:
    words = struct.unpack(f"<{len(payload) // 4}I", payload)
    s = sum(words) & 0xFFFFFFFF
    return ((s >> 16) + (s & 0xFFFF)) & 0xFFFF


def _parse_slot_sectors(sav_bytes: bytes, slot_idx: int) -> tuple[int, dict[int, bytes]] | None:
    secs: dict[int, bytes] = {}
    ctr_seen: int | None = None
    for phys in range(slot_idx * 14, (slot_idx + 1) * 14):
        blk = sav_bytes[phys * SECTOR_SIZE:(phys + 1) * SECTOR_SIZE]
        sid, csum, sig, ctr = struct.unpack_from("<HHII", blk, 0xFF4)
        if sig != SECTOR_SIGNATURE or sid >= 14 or sid in secs:
            return None
        if csum != _sector_checksum(blk[:SECTOR_SIZES[sid]]):
            return None
        if ctr_seen is not None and ctr_seen != ctr:
            return None
        ctr_seen = ctr
        secs[sid] = blk
    if len(secs) != 14 or ctr_seen is None:
        return None
    return ctr_seen, secs


def _close(g: Game | None, work: Path, cid: str | None = None):
    try:
        if g is not None:
            if cid and ARTIFACTS_DIR is not None:
                ARTIFACTS_DIR.mkdir(parents=True, exist_ok=True)
                g.cmd(cmd="capture_frame", path=str((ARTIFACTS_DIR / f"{cid}.png").resolve()))
            g.close()
            for d in getattr(g, "previous_run_dirs", []) or []:
                shutil.rmtree(d, ignore_errors=True)
            if getattr(g, "run_dir", None):
                shutil.rmtree(g.run_dir, ignore_errors=True)
    finally:
        shutil.rmtree(work, ignore_errors=True)


# ── gsav01: Real retail .sav import into firered-app & re-export ─────────────
@case("gsav01-retail-squirrels-sav-import-and-live-overworld-boot",
      "Import real retail 128 KiB .sav into firered-app, verify live overworld state, & re-export valid .sav")
def gsav01_retail_import():
    require(RETAIL_SAV.is_file() and RETAIL_SAV.stat().st_size == GBA_SAV_SIZE,
            f"Missing retail .sav fixture: {RETAIL_SAV}")
    work = new_run_dir("frlg-gsav01-")
    sav_copy = work / "retail.sav"
    shutil.copyfile(RETAIL_SAV, sav_copy)
    g = Game(save_path=sav_copy, cwd=work)
    try:
        g.wait("control_ready", 400)
        st = g.st()
        require(st["map"] == "PalletTown" and (st["x"], st["y"]) == (6, 8),
                f"Expected PalletTown (6,8) from retail .sav: {st['map']} ({st['x']},{st['y']})")
        # Walk 1 step down and save back into `retail.sav` (`counter` advances `1 -> 2` into Slot 0!)
        g.tap("down", gap=20)
        g.save()
        raw_after = sav_copy.read_bytes()
        require(len(raw_after) == GBA_SAV_SIZE, f"Expected 131072 bytes: {len(raw_after)}")
        slot0 = _parse_slot_sectors(raw_after, 0)
        slot1 = _parse_slot_sectors(raw_after, 1)
        require(slot0 is not None and slot1 is not None and slot0[0] == slot1[0] + 1,
                f"Expected dual-slot counter increment (Slot 1 ctr=1 -> Slot 0 ctr=2): s0={slot0 and slot0[0]} s1={slot1 and slot1[0]}")
    finally:
        _close(g, work, "gsav01")


# ── gsav02: Rotated sector ring & corrupted active-slot fallback ─────────────
@case("gsav02-dual-slot-rotated-ring-and-corrupted-checksum-fallback",
      "Rotated physical sector ring (id + shift) % 14 loads cleanly & 1-byte active-slot corruption falls back to backup slot")
def gsav02_dual_slot_fallback():
    work = new_run_dir("frlg-gsav02-")
    try:
        sb_old = SaveBuilder(player_name="RED", trainer_id=10001)
        sb_old.money(12345)
        sb_old.position("ViridianCity", 23, 26)
        sb_old.party_add("PIKACHU", 18, moves=["THUNDERBOLT", "QUICK_ATTACK"])
        j_old = work / "old.json"
        sb_old.write(j_old)

        sav_path = work / "dual.sav"
        subprocess.run([str(BIN), "--load", str(j_old), "--export-sav", str(sav_path)], check=True, capture_output=True)
        # Rotate Slot 1's 14 physical sectors by +5 to emulate hardware wear-leveling ring shift!
        raw1 = bytearray(sav_path.read_bytes())
        orig_secs = [bytes(raw1[(14 + i) * SECTOR_SIZE:(14 + i + 1) * SECTOR_SIZE]) for i in range(14)]
        for i in range(14):
            dst = 14 + ((i + 5) % 14)
            raw1[dst * SECTOR_SIZE:(dst + 1) * SECTOR_SIZE] = orig_secs[i]
        sav_path.write_bytes(raw1)

        # Verify rotated Slot 1 boots at ViridianCity (23, 26) with money=12345:
        g1 = Game(save_path=sav_path, cwd=work)
        try:
            g1.wait("control_ready", 400)
            require(g1.pos() == ("ViridianCity", 23, 26) and g1.st()["money"] == 12345,
                    f"Rotated ring failed: pos={g1.pos()} money={g1.st()['money']}")
        finally:
            g1.close()

        # Now write a newer Slot 0 (`counter=2`, `CeruleanCity`, `money=77777`) on top of `dual.sav`:
        sb_new = SaveBuilder(player_name="RED", trainer_id=10001)
        sb_new.money(77777)
        sb_new.position("CeruleanCity", 19, 18)
        sb_new.party_add("RAICHU", 40, moves=["THUNDERBOLT"])
        j_new = work / "new.json"
        sb_new.write(j_new)
        subprocess.run([str(BIN), "--load", str(j_new), "--export-sav", str(sav_path)], check=True, capture_output=True)

        # Corrupt 1 byte inside Slot 0 (sector 1 payload) -> loader MUST fall back to rotated Slot 1 (`ViridianCity`, `12345`)!
        corrupted = bytearray(sav_path.read_bytes())
        corrupted[1 * SECTOR_SIZE + 32] ^= 0xFF
        sav_path.write_bytes(corrupted)

        g2 = Game(save_path=sav_path, cwd=work)
        try:
            g2.wait("control_ready", 400)
            st2 = g2.st()
            require(g2.pos() == ("ViridianCity", 23, 26) and st2["money"] == 12345 and st2["party"][0]["sp"] == "PIKACHU",
                    f"Corrupt active slot must fall back to backup slot: pos={g2.pos()} money={st2['money']} party={st2['party']}")
        finally:
            _close(g2, work, "gsav02")
    finally:
        shutil.rmtree(work, ignore_errors=True)


# ── gsav03: 6-mon Party + 14 PC Boxes + Hoenn IDs + Egg + Ribbons + Fateful ──
@case("gsav03-party-hoenn-pc-boxes-egg-ribbons-fateful-roundtrip",
      "6-mon Party + 14 PC Boxes (sparse slots, Hoenn internal IDs, Egg, Shiny, Ribbons, Fateful Deoxys, PP Ups) roundtrip")
def gsav03_party_and_pc():
    work = new_run_dir("frlg-gsav03-")
    sb = SaveBuilder(player_name="LEAF", player_female=True, rival_name="BLUE", trainer_id=0x12341230)
    sb.enable_national_dex()
    sb.position("VermilionCity", 18, 20)
    # Shiny PID (`(0x1234 ^ 0x1230 ^ 0x0000 ^ 0x0003) == 7 < 8`!)
    sb.party_add(
        "METAGROSS", 75,
        moves=["METEOR_MASH", "EARTHQUAKE", "PSYCHIC", "AGILITY"],
        ivs=[31, 31, 30, 29, 28, 27],
        evs=[252, 252, 6, 0, 0, 0],
        pp_ups=[3, 2, 1, 0],
        nickname="TITAN",
        held_item="LEFTOVERS",
        personality=0x00000003,
        ot_id=0x12341230,
        ot_name="LEAF",
        ot_female=True,
        champion_ribbon=True,
        ribbons={"effort_ribbon": True, "cool_ribbon": 4},
        pokerus=0x24,
    )
    sb.party_add("TOGEPI", 5, moves=["GROWL", "CHARM"], is_egg=True, egg_steps=15)
    sb.party_add("DEOXYS", 30, moves=["PSYCHO_BOOST"], modern_fateful_encounter=True, met_location=200, met_level=30)
    sb.data["pc_current_box"] = 13
    boxes = [{"name": f"BOX{i+1}", "wallpaper": i % 4, "mons": [], "slot_positions": []} for i in range(14)]
    ray_sb = SaveBuilder()
    ray_sb.party_add("RAYQUAZA", 70, moves=["OUTRAGE", "EXTREME_SPEED"], nickname="SKYKING")
    boxes[13]["name"] = "HOENN14"
    boxes[13]["wallpaper"] = 3
    boxes[13]["mons"] = [ray_sb.data["party"][0]]
    boxes[13]["slot_positions"] = [19]
    sb.data["pc_boxes"] = boxes

    j_in = work / "in.json"
    sav_mid = work / "mid.sav"
    j_out = work / "out.json"
    sb.write(j_in)
    subprocess.run([str(BIN), "--load", str(j_in), "--export-sav", str(sav_mid)], check=True, capture_output=True)
    subprocess.run([str(BIN), "--import-sav", str(sav_mid), "--save", str(j_out)], check=True, capture_output=True)

    g = Game(save_path=sav_mid, cwd=work)
    try:
        g.wait("control_ready", 400)
        out = json.loads(j_out.read_text())
        p0 = out["party"][0]
        require(
            p0["species"] == "METAGROSS"
            and p0["nickname"] == "TITAN"
            and p0["shiny"] is True
            and p0["evs"] == [252, 252, 6, 0, 0, 0]
            and p0["pp_ups"] == [3, 2, 1, 0]
            and p0["champion_ribbon"] is True
            and p0["ribbons"]["effort_ribbon"] is True
            and p0["ribbons"]["cool_ribbon"] == 4
            and p0["pokerus"] == 0x24,
            f"Metagross fields lost in .sav roundtrip: {p0}",
        )
        require(out["party"][1]["is_egg"] is True and out["party"][1]["species"] == "TOGEPI" and out["party"][1]["egg_steps"] == 15,
                f"Egg fields lost in .sav roundtrip: {out['party'][1]}")
        require(out["party"][2]["species"] == "DEOXYS" and out["party"][2]["modern_fateful_encounter"] is True,
                f"Fateful Deoxys lost in .sav roundtrip: {out['party'][2]}")
        b13 = out["pc_boxes"][13]
        require(out["pc_current_box"] == 13 and b13["name"] == "HOENN14" and b13["slot_positions"] == [19] and b13["mons"][0]["species"] == "RAYQUAZA",
                f"PC Box 14 sparse slot lost in .sav roundtrip: {b13}")
    finally:
        _close(g, work, "gsav03")


# ── gsav04: Encrypted money/coins/powder/stats/5-pocket Bag + PC Items ───────
@case("gsav04-encryption-key-money-coins-powder-stats-and-five-bag-pockets",
      "Encrypted money, coins, berry_powder, game_stats, & all 5 Bag pockets (+ physical holes) + unencrypted pc_items roundtrip")
def gsav04_encrypted_economy_and_bag():
    work = new_run_dir("frlg-gsav04-")
    try:
        sb = SaveBuilder()
        sb.money(987654)
        sb.coins(6543)
        sb.position("CeladonCity", 40, 12)
        sb.party_add("SNORLAX", 50, moves=["BODY_SLAM"])
        sb.data["berry_powder"] = 34567
        sb.data["registered_item"] = "BICYCLE"
        sb.data["bag"] = {
            "slots": [
                ["SUPER_POTION", 25],
                ["BICYCLE", 1],
                ["TOWN_MAP", 1],
                ["ULTRA_BALL", 33],
                ["TM24", 2],
                ["SITRUS_BERRY", 17],
            ],
            "kind": "Field",
            "physical_holes": [{"pocket": "ITEMS", "index": 0}],
        }
        sb.data["pc_items"] = {"slots": [["RARE_CANDY", 44], ["PP_UP", 9]], "kind": "Pc"}
        sb.data["game_stats"] = [["GAME_STAT_SAVED_GAME", 12], ["GAME_STAT_POKEMON_TRADES", 7], ["GAME_STAT_STEPS", 4321]]

        j_in = work / "in.json"
        sav_p = work / "econ.sav"
        j_out = work / "out.json"
        sb.write(j_in)
        subprocess.run([str(BIN), "--load", str(j_in), "--export-sav", str(sav_p)], check=True, capture_output=True)
        subprocess.run([str(BIN), "--import-sav", str(sav_p), "--save", str(j_out)], check=True, capture_output=True)
        out = json.loads(j_out.read_text())
        bag_map = dict(out["bag"]["slots"])
        pc_map = dict(out["pc_items"]["slots"])
        stats_map = dict(out["game_stats"])
        require(
            out["money"] == 987654
            and out["coins"] == 6543
            and out["berry_powder"] == 34567
            and out.get("registered_item") == "BICYCLE"
            and bag_map.get("SUPER_POTION") == 25
            and bag_map.get("BICYCLE") == 1
            and bag_map.get("ULTRA_BALL") == 33
            and bag_map.get("TM24") == 2
            and bag_map.get("SITRUS_BERRY") == 17
            and out["bag"].get("physical_holes") == [{"pocket": "ITEMS", "index": 0}]
            and pc_map == {"RARE_CANDY": 44, "PP_UP": 9}
            and stats_map.get("GAME_STAT_SAVED_GAME") == 12
            and stats_map.get("GAME_STAT_POKEMON_TRADES") == 7,
            f"Economy/bag roundtrip mismatch: {out}",
        )
    finally:
        shutil.rmtree(work, ignore_errors=True)


# ── gsav05: Pokedex 3-way seen mirror + National Dex magic + Unown/Spinda PIDs
@case("gsav05-pokedex-three-way-seen-mirror-and-national-magic",
      "SB2.pokedex.seen, SB1.seen1 (0x05F8), & SB1.seen2 (0x3A18) match byte-for-byte with 0xDA/0xB9 National Dex magic")
def gsav05_pokedex_mirrors():
    work = new_run_dir("frlg-gsav05-")
    try:
        sb = SaveBuilder()
        sb.enable_national_dex()
        sb.position("PalletTown", 6, 8)
        sb.party_add("UNOWN", 25, moves=["HIDDEN_POWER"])
        sb.data["dex_caught"] = ["BULBASAUR", "PIKACHU", "MEWTWO", "TREECKO", "DEOXYS"]
        sb.data["dex_seen"] = ["BULBASAUR", "PIKACHU", "MEWTWO", "TREECKO", "DEOXYS", "LATIOS"]
        sb.data["dex_personalities"] = {"unown": 0xCAFEBABE, "spinda": 0x13579BDF}

        j_in = work / "in.json"
        sav_p = work / "dex.sav"
        j_out = work / "out.json"
        sb.write(j_in)
        subprocess.run([str(BIN), "--load", str(j_in), "--export-sav", str(sav_p)], check=True, capture_output=True)

        raw = sav_p.read_bytes()
        parsed = _parse_slot_sectors(raw, 1)
        require(parsed is not None, "Slot 1 must be valid")
        secs = parsed[1]
        sb2 = secs[0][:0x0F24]
        sb1 = secs[1][:0x0F80] + secs[2][:0x0F80] + secs[3][:0x0F80] + secs[4][:0x0EE8]
        require(sb2[0x018 + 2] == 0xDA and sb2[0x018 + 3] == 0xB9,
                f"Expected Pokedex magic (0xDA, 0xB9): {(hex(sb2[0x1A]), hex(sb2[0x1B]))}")
        seen_sb2 = sb2[0x05C:0x090]
        seen1 = sb1[0x05F8:0x062C]
        seen2 = sb1[0x3A18:0x3A4C]
        require(seen_sb2 == seen1 == seen2 and any(b != 0 for b in seen_sb2),
                "All three Pokedex seen bitfields (SB2, SB1.seen1, SB1.seen2) must match byte-for-byte")

        subprocess.run([str(BIN), "--import-sav", str(sav_p), "--save", str(j_out)], check=True, capture_output=True)
        out = json.loads(j_out.read_text())
        require(
            set(out["dex_caught"]) == {"BULBASAUR", "PIKACHU", "MEWTWO", "TREECKO", "DEOXYS"}
            and "LATIOS" in out["dex_seen"]
            and out["dex_personalities"] == {"unown": 0xCAFEBABE, "spinda": 0x13579BDF},
            f"Pokedex roundtrip mismatch: {out['dex_caught']} {out['dex_personalities']}",
        )
    finally:
        shutil.rmtree(work, ignore_errors=True)


# ── gsav06: Hall of Fame sectors 28..29 & Trainer Tower records ──────────────
@case("gsav06-hall-of-fame-sectors-and-trainer-tower-encrypted-records",
      "Hall of Fame sectors 28..29 (special 0xFF4 checksum footer) & Trainer Tower best clear times roundtrip")
def gsav06_hof_and_tower():
    work = new_run_dir("frlg-gsav06-")
    try:
        sb = SaveBuilder()
        sb.position("PalletTown", 6, 8)
        sb.party_add("CHARIZARD", 68, moves=["FLAMETHROWER"])
        sb.data["hall_of_fame"] = [[["CHARIZARD", 68], ["LAPRAS", 65]], [["MEWTWO", 80]]]
        sb.data["tower_records"] = [[0, 9876], [1, 15432]]
        sb.data["tower_prize_modes"] = [0, 1]

        j_in = work / "in.json"
        sav_p = work / "hof.sav"
        j_out = work / "out.json"
        sb.write(j_in)
        subprocess.run([str(BIN), "--load", str(j_in), "--export-sav", str(sav_p)], check=True, capture_output=True)

        raw = sav_p.read_bytes()
        for sec_idx in (28, 29):
            sec = raw[sec_idx * SECTOR_SIZE:(sec_idx + 1) * SECTOR_SIZE]
            csum, pad, sig, ctr = struct.unpack_from("<HHII", sec, 0xFF4)
            require(sig == SECTOR_SIGNATURE and pad == 0 and ctr == 0 and csum == _sector_checksum(sec[:0x0F80]),
                    f"Invalid HoF sector {sec_idx} footer")

        subprocess.run([str(BIN), "--import-sav", str(sav_p), "--save", str(j_out)], check=True, capture_output=True)
        out = json.loads(j_out.read_text())
        require(
            len(out["hall_of_fame"]) == 2
            and out["hall_of_fame"][0][0] == ["CHARIZARD", 68]
            and out["hall_of_fame"][1][0] == ["MEWTWO", 80]
            and out["tower_records"] == [[0, 9876], [1, 15432]]
            and out["tower_prize_modes"] == [0, 1],
            f"HoF/Tower roundtrip mismatch: {out['hall_of_fame']} {out['tower_records']}",
        )
    finally:
        shutil.rmtree(work, ignore_errors=True)


# ── gsav07: Dual Daycares + Roamer + Fame Checker + Enigma Berry ─────────────
@case("gsav07-daycares-roamer-fame-checker-and-enigma-berry-roundtrip",
      "Route 5 Daycare, Four Island 2-slot Breeding Daycare, Roamer, Fame Checker, & Enigma Berry roundtrip")
def gsav07_subsystems_roundtrip():
    work = new_run_dir("frlg-gsav07-")
    try:
        sb = SaveBuilder()
        sb.enable_national_dex()
        sb.position("FourIsland", 18, 20)
        sb.party_add("BLASTOISE", 60, moves=["SURF"])
        d_mon = SaveBuilder()
        d_mon.party_add("PIKACHU", 22, moves=["THUNDERBOLT"])
        d_mon.party_add("DITTO", 30, moves=["TRANSFORM"])
        d_mon.party_add("EEVEE", 15, moves=["TACKLE"])
        sb.data["daycare"] = {"mon": d_mon.data["party"][2], "steps": 777}
        sb.data["daycare_four_island"] = {"mon": d_mon.data["party"][0], "steps": 333}
        sb.data["daycare2"] = {"mon": d_mon.data["party"][1], "steps": 444}
        sb.data["daycare_breeding"] = {"offspring_personality": 0x4321, "step_counter": 200}
        sb.data["roamer"] = {
            "species": "RAIKOU",
            "level": 50,
            "ivs": [31, 30, 29, 28, 27, 26],
            "hp": 135,
            "personality": 0x55667788,
            "status": "Paralysis",
            "active": True,
            "location": "Route2",
            "history": ["", "", ""],
        }
        sb.data["fame_checker"] = [3, 15, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
        sb.data["enigma_berry"] = {
            "name": "NUTPEA",
            "firmness": 2,
            "size": 120,
            "max_yield": 3,
            "min_yield": 2,
            "stage_duration": 6,
            "spicy": 10,
            "dry": 10,
            "sweet": 0,
            "bitter": 0,
            "sour": 0,
            "smoothness": 20,
            "item_effect": [0] * 18,
            "hold_effect": 29,
            "hold_effect_param": 0,
            "checksum": 0,
        }

        j_in = work / "in.json"
        sav_p = work / "sub.sav"
        j_out = work / "out.json"
        sb.write(j_in)
        subprocess.run([str(BIN), "--load", str(j_in), "--export-sav", str(sav_p)], check=True, capture_output=True)
        subprocess.run([str(BIN), "--import-sav", str(sav_p), "--save", str(j_out)], check=True, capture_output=True)
        out = json.loads(j_out.read_text())
        require(
            out["daycare"]["mon"]["species"] == "EEVEE" and out["daycare"]["steps"] == 777
            and out["daycare_four_island"]["mon"]["species"] == "PIKACHU" and out["daycare_four_island"]["steps"] == 333
            and out["daycare2"]["mon"]["species"] == "DITTO" and out["daycare2"]["steps"] == 444
            and out["daycare_breeding"] == {"offspring_personality": 0x4321, "step_counter": 200}
            and out["roamer"]["species"] == "RAIKOU" and out["roamer"]["hp"] == 135 and out["roamer"]["status"] == "Paralysis"
            and out["fame_checker"][:2] == [3, 15]
            and out["enigma_berry"]["name"] == "NUTPEA" and out["enigma_berry"]["hold_effect"] == 29,
            f"Subsystem .sav roundtrip mismatch: {out}",
        )
    finally:
        shutil.rmtree(work, ignore_errors=True)


# ── gsav08: CLI --import-sav, --export-sav, --load .sav, --screenshot ────────
@case("gsav08-cli-import-sav-export-sav-and-headless-screenshot-boot",
      "CLI --import-sav, --export-sav, and --load <file.sav> --screenshot <out.png> execute cleanly")
def gsav08_cli_flags():
    work = new_run_dir("frlg-gsav08-")
    try:
        out_sav = work / "fresh_pewter.sav"
        res1 = subprocess.run(
            [str(BIN), "--map", "PewterCity", "--export-sav", str(out_sav)],
            check=True, capture_output=True, text=True,
        )
        require("OK map=PewterCity" in res1.stdout and out_sav.stat().st_size == GBA_SAV_SIZE,
                f"--export-sav failed: {res1.stdout} {res1.stderr}")

        out_json = work / "imported.json"
        res2 = subprocess.run(
            [str(BIN), "--import-sav", str(out_sav), "--save", str(out_json)],
            check=True, capture_output=True, text=True,
        )
        require("OK map=PewterCity" in res2.stdout and json.loads(out_json.read_text())["map"] == "PewterCity",
                f"--import-sav failed: {res2.stdout}")

        png = work / "shot.png"
        subprocess.run(
            [str(BIN), "--load", str(out_sav), "--frames", "10", "--screenshot", str(png)],
            check=True, capture_output=True, text=True,
        )
        require(png.is_file() and png.stat().st_size > 500, f"Expected non-empty PNG from --load .sav: {png}")
        if ARTIFACTS_DIR is not None:
            ARTIFACTS_DIR.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(png, ARTIFACTS_DIR / "gsav08.png")
    finally:
        shutil.rmtree(work, ignore_errors=True)


# ── gsav09: Live mGBA <- firered-app E2E (CONTINUE + Walk + In-Game SAVE) ────
@case("gsav09-live-mgba-retail-rom-continues-firered-app-sav-and-saves",
      "Export .sav from firered-app -> boot retail BPRE v1.0 ROM in headless mGBA -> CONTINUE into overworld, walk & SAVE")
def gsav09_live_mgba_from_app():
    global SHARED_MGBA_SAV, SHARED_MGBA_POS
    if not ROM.is_file() and os.environ.get("FIRERED_REQUIRE_ROM") != "1":
        print(
            "  [SKIP] gsav09-live-mgba-retail-rom-continues-firered-app-sav-and-saves (local retail ROM absent)",
            flush=True,
        )
        return "SKIP"
    require(ROM.is_file(), f"Missing retail FireRed ROM at {ROM}")
    mgba_bin = ensure_mgba()
    work = new_run_dir("frlg-gsav09-")
    try:
        sb = SaveBuilder(player_name="RED", rival_name="BLUE", trainer_id=0x13572468)
        sb.data["text_speed"] = 2
        sb.money(88888)
        sb.position("PalletTown", 6, 8, facing=0)
        sb.flag("FLAG_SYS_POKEMON_GET", True)
        sb.flag("FLAG_SYS_POKEDEX_GET", True)
        sb.flag("FLAG_OPENED_START_MENU", True)
        sb.party_add("CHARIZARD", 55, moves=["FLAMETHROWER", "FLY", "SLASH", "DRAGON_CLAW"], ivs=[31] * 6)
        sb.give_item("MAX_POTION", 12)
        j_seed = work / "seed.json"
        sb.write(j_seed)

        rom_copy = work / "rom.gba"
        rom_sav = work / "rom.sav"
        shutil.copyfile(ROM, rom_copy)
        subprocess.run([str(BIN), "--load", str(j_seed), "--export-sav", str(rom_sav)], check=True, capture_output=True)
        ctr_before = _parse_slot_sectors(rom_sav.read_bytes(), 1)[0]

        shot_path = (ARTIFACTS_DIR / "gsav09.png").resolve() if ARTIFACTS_DIR is not None else (work / "mgba_overworld.png").resolve()
        if ARTIFACTS_DIR is not None:
            ARTIFACTS_DIR.mkdir(parents=True, exist_ok=True)
        report_path = (work / "mgba_report.json").resolve()

        lua_code = f"""
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function tap(k, hold_n, gap_n)
  emu:addKey(k); frames(hold_n or 6); emu:clearKey(k); frames(gap_n or 24)
end
local function read8(a) return emu:read8(a) & 0xFF end
local function read16(a) return emu:read16(a) & 0xFFFF end
local function read32(a) return emu:read32(a) & 0xFFFFFFFF end
local function s16(v) if v >= 0x8000 then return v - 0x10000 end return v end

-- Boot through Copyright + Game Freak + Intro -> Title Screen -> Main Menu CONTINUE -> Overworld!
frames(2000)
tap(C.GBA_KEY.START, 8, 120)
tap(C.GBA_KEY.START, 8, 120)
-- Main Menu: press A on CONTINUE (top row), then B to dismiss any recap
tap(C.GBA_KEY.A, 8, 180)
tap(C.GBA_KEY.B, 8, 90)
frames(120)

local sb1 = read32(0x03005008)
local sb2 = read32(0x0300500C)
if sb1 < 0x02000000 or sb1 >= 0x02040000 then
  sb1 = read32(0x0300500C)
  sb2 = read32(0x03005010)
end

local x0 = s16(read16(sb1 + 0x00))
local y0 = s16(read16(sb1 + 0x02))
local key = read32(sb2 + 0xF20)
local money = (read32(sb1 + 0x290) ~ key) & 0xFFFFFFFF
local pcount = read32(sb1 + 0x34)
local lv0 = read8(sb1 + 0x38 + 0x54)

-- Walk 1 tile DOWN in PalletTown: (6, 8) -> (6, 9) (player already faces DOWN so 1 tap moves 1 tile!):
for _ = 1, 4 do
  if s16(read16(sb1 + 0x02)) ~= y0 then break end
  tap(C.GBA_KEY.DOWN, 22, 30)
end
local x1 = s16(read16(sb1 + 0x00))
local y1 = s16(read16(sb1 + 0x02))
emu:screenshot({json.dumps(str(shot_path))})

-- Open Start Menu in retail FireRed (POKEDEX, POKEMON, BAG, RED, SAVE, OPTION, EXIT -> SAVE is 4 downs from top!):
tap(C.GBA_KEY.START, 8, 45)
for _ = 1, 4 do tap(C.GBA_KEY.DOWN, 6, 22) end
-- Select SAVE -> YES -> advance "There is already a saved file." -> YES overwrite -> wait Flash write!
for _ = 1, 6 do tap(C.GBA_KEY.A, 8, 95) end
frames(260)

local f = assert(io.open({json.dumps(str(report_path))}, "w"))
f:write(string.format(
  '{{"sb1":%u,"x0":%d,"y0":%d,"x1":%d,"y1":%d,"money":%u,"pcount":%u,"lv0":%u}}\\n',
  sb1, x0, y0, x1, y1, money, pcount, lv0
))
f:close()
print("mgba sav interop finished")
"""
        lua_file = work / "drive_continue_save.lua"
        lua_file.write_text(lua_code)

        proc = subprocess.run(
            [str(Path(mgba_bin).resolve()), str(rom_copy), str(lua_file)],
            cwd=work, capture_output=True, text=True, timeout=180,
        )
        require(proc.returncode == 0 and report_path.is_file(),
                f"mGBA run failed (rc={proc.returncode}): stdout={proc.stdout[-400:]} stderr={proc.stderr[-400:]}")
        rep = json.loads(report_path.read_text())
        require(
            (rep["x0"], rep["y0"]) == (6, 8)
            and rep["x1"] == 6 and rep["y1"] > 8
            and rep["money"] == 88888
            and rep["pcount"] == 1
            and rep["lv0"] == 55,
            f"Retail BPRE inside mGBA did not resume/walk expected state: {rep}",
        )
        SHARED_MGBA_POS = (rep["x1"], rep["y1"])

        # Verify mGBA flushed a new retail save slot (`counter > ctr_before`) into `rom.sav`!
        raw_after = rom_sav.read_bytes()
        s0 = _parse_slot_sectors(raw_after, 0)
        s1 = _parse_slot_sectors(raw_after, 1)
        max_ctr = max([x[0] for x in (s0, s1) if x is not None], default=0)
        require(max_ctr > ctr_before,
                f"Expected mGBA in-game SAVE to advance saveCounter > {ctr_before}: s0={s0 and s0[0]} s1={s1 and s1[0]}")

        # Persist a copy for `gsav10` inside `ROOT / "tmp"` (cleaned up at end of `gsav10`)!
        shared_dir = ROOT.parent / "tmp"
        shared_dir.mkdir(parents=True, exist_ok=True)
        SHARED_MGBA_SAV = shared_dir / f"mgba_saved_{os.getpid()}.sav"
        shutil.copyfile(rom_sav, SHARED_MGBA_SAV)
    finally:
        shutil.rmtree(work, ignore_errors=True)


# ── gsav10: Live mGBA -> firered-app E2E (Load mGBA-saved .sav in app) ───────
@case("gsav10-firered-app-loads-mgba-retail-written-sav-seamlessly",
      "Boot firered-app directly on the .sav written by retail BPRE inside mGBA & verify walked tile, party, bag, & stats")
def gsav10_app_loads_mgba_sav():
    global SHARED_MGBA_SAV, SHARED_MGBA_POS
    if not ROM.is_file() and os.environ.get("FIRERED_REQUIRE_ROM") != "1":
        print(
            "  [SKIP] gsav10-firered-app-loads-mgba-retail-written-sav-seamlessly (local retail ROM absent)",
            flush=True,
        )
        return "SKIP"
    if SHARED_MGBA_SAV is None or not SHARED_MGBA_SAV.is_file():
        gsav09_live_mgba_from_app()
    require(SHARED_MGBA_SAV is not None and SHARED_MGBA_SAV.is_file() and SHARED_MGBA_POS is not None,
            "Missing mGBA-saved .sav from gsav09")
    expected_pos = ("PalletTown", SHARED_MGBA_POS[0], SHARED_MGBA_POS[1])

    work = new_run_dir("frlg-gsav10-")
    sav_in = work / "from_mgba.sav"
    shutil.copyfile(SHARED_MGBA_SAV, sav_in)
    try:
        SHARED_MGBA_SAV.unlink(missing_ok=True)
    except OSError:
        pass
    SHARED_MGBA_SAV = None

    j_inspect = work / "from_mgba.json"
    subprocess.run([str(BIN), "--import-sav", str(sav_in), "--save", str(j_inspect)], check=True, capture_output=True)
    inspected = json.loads(j_inspect.read_text())
    stats_map = dict(inspected.get("game_stats") or [])
    bag_map = dict(inspected["bag"]["slots"])

    g = Game(save_path=sav_in, cwd=work)
    try:
        g.wait("control_ready", 400)
        st = g.st()
        require(
            g.pos() == expected_pos
            and st["money"] == 88888
            and len(st["party"]) == 1
            and st["party"][0]["sp"] == "CHARIZARD"
            and st["party"][0]["lv"] == 55
            and bag_map.get("MAX_POTION") == 12
            and stats_map.get("GAME_STAT_SAVED_GAME", 0) >= 1
            and inspected.get("play_frames", 0) > 0,
            f"firered-app failed to resume mGBA-saved .sav state: pos={g.pos()} st={st} stats={stats_map} bag={bag_map}",
        )
    finally:
        _close(g, work, "gsav10")


def run_selected(only: str | None = None, artifacts: Path | None = None) -> tuple[int, int]:
    global ARTIFACTS_DIR
    if artifacts is not None:
        ARTIFACTS_DIR = Path(artifacts)
    ensure_binary()
    selected = CASES
    if only:
        tokens = [t.strip() for t in only.split(",") if t.strip()]
        selected = [c for c in CASES if any(c[0] == t or c[0].startswith(t) for t in tokens)]
    passed = 0
    failed = 0
    for cid, desc, fn in selected:
        ct0 = time.time()
        try:
            res = fn()
            passed += 1
            if res != "SKIP":
                print(f"  [PASS] {cid} ({time.time() - ct0:.2f}s) — {desc}", flush=True)
        except Exception as exc:
            failed += 1
            print(f"  [FAIL] {cid}: {exc}", file=sys.stderr, flush=True)
    return passed, failed


def main(argv: list[str] | None = None) -> int:
    global ARTIFACTS_DIR
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--list", action="store_true", help="List all cases and exit")
    parser.add_argument("--only", help="Comma-separated case IDs/prefixes (e.g. gsav01,gsav09)")
    parser.add_argument("--artifacts", help="Directory to save end-of-case PNG screenshots")
    args = parser.parse_args(argv)
    if args.list:
        for cid, desc, _ in CASES:
            print(f"{cid}: {desc}")
        return 0
    if args.artifacts:
        ARTIFACTS_DIR = Path(args.artifacts)
    t0 = time.time()
    passed, failed = run_selected(args.only, ARTIFACTS_DIR)
    total = passed + failed
    print(f"\nSUMMARY: {passed}/{total} GBA .sav Interoperability cases passed in {time.time() - t0:.2f}s.")
    return 0 if failed == 0 else 1


if __name__ == "__main__":
    raise SystemExit(main())
