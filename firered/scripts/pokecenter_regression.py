#!/usr/bin/env python3
"""Dedicated Pokémon Center healing regression suite (`pc01`–`pc10`).

Verifies retail Pokémon FireRed (BPRE v1.0 / `pret/pokefirered`) healing semantics
across Nurse Joy interactions, machine ball-placement & commit timing, status cures,
PP-Up bonuses, Day-Care Eggs, respawn (`setrespawn`) vs refusal/whiteout, 1F/2F
escalators, special lobbies (Indigo Plateau & Trainer Tower), and out-of-center heals
(Pallet Mom & Pokémon Tower 5F Purified Zone).

Usage:
    python3 firered/scripts/pokecenter_regression.py --list
    SDL_AUDIODRIVER=dummy python3 -B firered/scripts/pokecenter_regression.py [--only pc01,pc04] [--artifacts DIR]
"""

import argparse
import json
import shutil
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))

from frlg import Game, new_run_dir, require  # noqa: E402
import playthrough_frlg as p  # noqa: E402
from sapphire_playthrough import observe_field_text, scene  # noqa: E402
from save_builder import SaveBuilder  # noqa: E402
from scenarios import _step_into_route1_wild_battle  # noqa: E402
from trainer_tower_playthrough import save_with_menu  # noqa: E402

CASES = []
ARTIFACTS_DIR: Path | None = None


def case(cid: str, desc: str):
    def deco(fn):
        CASES.append((cid, desc, fn))
        return fn
    return deco


def _boot_builder(sb: SaveBuilder) -> tuple[Game, Path]:
    work = new_run_dir("frlg-pc-")
    sav = sb.write(work / "save.json")
    g = Game(save_path=sav, cwd=work, automatic_repels=False)
    g.wait("control_ready", 400)
    return g, work


def _close(g: Game, work: Path, cid: str):
    try:
        if ARTIFACTS_DIR is not None:
            ARTIFACTS_DIR.mkdir(parents=True, exist_ok=True)
            g.cmd(cmd="capture_frame", path=str(ARTIFACTS_DIR / f"{cid}.png"))
    finally:
        g.close()
        shutil.rmtree(work, ignore_errors=True)


def talk_nurse(g: Game, *, stand=(7, 4), facing="up", answer="YES"):
    """Talk to a Pokémon Center Nurse using real button inputs and observe the
    `FLDEFF_POKECENTER_HEAL` machine animation and exact `HealPlayerParty` timing."""
    p.walk(g, stand[0], stand[1], tries=300)
    g.face(facing)
    texts: list[str] = []
    g.tap("a", gap=2)
    scene(g, texts, [], stop_when=lambda st: bool(st.get("mchoice")))
    mc = g.st().get("mchoice") or {}
    mc_labels = mc.get("items") if isinstance(mc.get("items"), list) else mc.get("rows")
    require(mc_labels == ["YES", "NO"], f"expected Nurse YES/NO multichoice, got: {mc}")

    if answer == "NO":
        g.tap("down", gap=2)
        g.tap("a", gap=2)
    elif answer == "B":
        g.tap("b", gap=2)
    elif answer == "YES":
        g.tap("a", gap=2)
    else:
        raise ValueError(f"unsupported answer: {answer!r}")

    heal_total = None
    max_placed = 0
    hp_during_machine = None
    if answer in ("NO", "B"):
        scene(g, texts, [])
    else:
        # Advance until `FLDEFF_POKECENTER_HEAL` (`healing_native`) starts on the machine
        scene(g, texts, [], stop_when=lambda st: st.get("healing_native") is not None)
        while True:
            st = g.st()
            observe_field_text(st, texts)
            hn = st.get("healing_native")
            if hn is None or not hn.get("active"):
                break
            heal_total = hn.get("total")
            max_placed = max(max_placed, int(hn.get("placed") or 0))
            if hp_during_machine is None:
                hp_during_machine = [m["hp"] for m in st["party"]]
            g.step(2)
        scene(g, texts, [])

    joined = " ".join(" ".join(texts).split())
    return {
        "text": joined,
        "heal_total": heal_total,
        "max_placed": max_placed,
        "hp_during_machine": hp_during_machine,
    }


@case("pc01-decline-no-and-b", "Nurse Joy: declining via NO or B skips machine heal, keeps HP/PP/status unchanged, and leaves USED_POKECENTER at 0")
def pc01_decline_no_and_b():
    sb = SaveBuilder()
    sb.party_add("PIKACHU", 25, moves=["THUNDER_SHOCK", "QUICK_ATTACK"], pp=[0, 2], hp=1, status="Poison")
    sb.position("ViridianCity_PokemonCenter_1F", 7, 4)
    g, work = _boot_builder(sb)
    try:
        for ans in ("NO", "B"):
            res = talk_nurse(g, answer=ans)
            require("see you again" in res["text"].lower(), f"expected goodbye text on {ans}: {res['text']!r}")
            require(res["heal_total"] is None and res["max_placed"] == 0,
                    f"declining via {ans} must not start FLDEFF_POKECENTER_HEAL: {res}")
            st = g.st()
            mon = st["party"][0]
            require(mon["hp"] == 1 and mon["status"] == "Poison" and mon["pp"] == [0, 2],
                    f"declining via {ans} must preserve damaged HP/status/PP: {mon}")
            require(st.get("pokecenter_uses") == 0,
                    f"declining via {ans} must not increment GAME_STAT_USED_POKECENTER: {st.get('pokecenter_uses')}")
    finally:
        _close(g, work, "pc01")


@case("pc02-mixed-party-hp-faint-full", "Nurse Joy: 6-mon party (1 HP, fainted 0 HP, partial, full, Shedinja 1/1) places 6 balls and commits heal after machine")
def pc02_mixed_party_hp_faint_full():
    sb = SaveBuilder()
    sb.party_add("CHARIZARD", 50, moves=["FLAMETHROWER", "SLASH"], hp=1)
    sb.party_add("BLASTOISE", 50, moves=["SURF", "BITE"], hp=0)
    sb.party_add("VENUSAUR", 50, moves=["RAZOR_LEAF", "GROWTH"], hp=73)
    sb.party_add("PIKACHU", 35, moves=["THUNDERBOLT"])
    sb.party_add("SHEDINJA", 25, moves=["SHADOW_BALL"])
    sb.party_add("SNORLAX", 45, moves=["BODY_SLAM", "REST"], hp=0)
    sb.position("ViridianCity_PokemonCenter_1F", 7, 4)
    g, work = _boot_builder(sb)
    try:
        before_max = [m["max"] for m in g.st()["party"]]
        require(before_max[4] == 1, f"Shedinja max_hp must stay 1: {before_max}")
        res = talk_nurse(g, answer="YES")
        require("restored your" in res["text"].lower(), f"expected restore line: {res['text']!r}")
        require(res["heal_total"] == 6 and res["max_placed"] == 6,
                f"expected 6 balls placed on machine: {res}")
        require(res["hp_during_machine"] is not None
                and res["hp_during_machine"][0] == 1
                and res["hp_during_machine"][1] == 0,
                f"HealPlayerParty must run AFTER machine effect, not before: {res['hp_during_machine']}")
        st = g.st()
        for i, m in enumerate(st["party"]):
            require(m["hp"] == before_max[i] and m["status"] == "None",
                    f"slot {i} not restored to exact max_hp {before_max[i]}: {m}")
        require(st["party"][4]["max"] == 1 and st["party"][4]["hp"] == 1, "Shedinja must remain 1/1 HP")
        require(st.get("pokecenter_uses") == 1, f"expected pokecenter_uses == 1: {st.get('pokecenter_uses')}")
    finally:
        _close(g, work, "pc02")


@case("pc03-all-status-ailments", "Nurse Joy: cures Poison, Burn, Paralysis, Sleep, and Freeze simultaneously")
def pc03_all_status_ailments():
    sb = SaveBuilder()
    sb.party_add("ARBOK", 30, hp=10, status="Poison")
    sb.party_add("ARCANINE", 30, hp=15, status="Burn")
    sb.party_add("RAICHU", 30, hp=20, status="Paralysis")
    sb.party_add("JIGGLYPUFF", 30, hp=25, status={"Sleep": 3})
    sb.party_add("LAPRAS", 30, hp=30, status="Freeze")
    sb.position("ViridianCity_PokemonCenter_1F", 7, 4)
    g, work = _boot_builder(sb)
    try:
        statuses0 = [m["status"] for m in g.st()["party"]]
        require(statuses0 == ["Poison", "Burn", "Paralysis", "Sleep(3)", "Freeze"],
                f"unexpected initial statuses: {statuses0}")
        res = talk_nurse(g, answer="YES")
        require(res["heal_total"] == 5 and res["max_placed"] == 5, f"expected 5 machine balls: {res}")
        for m in g.st()["party"]:
            require(m["status"] == "None" and m["hp"] == m["max"], f"status/HP not cured: {m}")
    finally:
        _close(g, work, "pc03")


@case("pc04-pp-depletion-and-pp-ups", "Nurse Joy: restores 0-PP moves to exact CalculatePPWithBonus (PP_UP +20%/+40%/+60%)")
def pc04_pp_depletion_and_pp_ups():
    sb = SaveBuilder()
    # Base PPs: PSYCHIC=10, THUNDER=10, RECOVER=20, SWIFT=20 -> with ups [3,2,1,0] => [16, 14, 24, 20]
    sb.party_add(
        "MEWTWO", 70,
        moves=["PSYCHIC", "THUNDER", "RECOVER", "SWIFT"],
        pp=[0, 0, 1, 0],
        pp_ups=[3, 2, 1, 0],
        hp=9,
    )
    sb.position("ViridianCity_PokemonCenter_1F", 7, 4)
    g, work = _boot_builder(sb)
    try:
        require(g.st()["party"][0]["pp"] == [0, 0, 1, 0], f"initial PP mismatch: {g.st()['party'][0]}")
        talk_nurse(g, answer="YES")
        mon = g.st()["party"][0]
        require(mon["pp"] == [16, 14, 24, 20], f"expected PP-Up-boosted PPs [16, 14, 24, 20], got {mon['pp']}")
        require(mon["pp_ups"] == [3, 2, 1, 0], f"PP-Up counters must stay intact: {mon['pp_ups']}")
        require(mon["hp"] == mon["max"], f"HP must be full: {mon}")
    finally:
        _close(g, work, "pc04")


@case("pc05-party-with-eggs", "Nurse Joy: heals damaged/fainted teammates alongside Day-Care Egg without altering Egg state or hatch counter")
def pc05_party_with_eggs():
    sb = SaveBuilder()
    sb.party_add("PIKACHU", 30, moves=["THUNDERBOLT"], pp=[0], hp=5, status="Paralysis")
    sb.party_add("TOGEPI", 5, moves=["GROWL", "CHARM"], is_egg=True, egg_steps=11, friendship=70)
    sb.party_add("PIDGEOT", 40, moves=["WING_ATTACK"], pp=[0], hp=0)
    sb.position("ViridianCity_PokemonCenter_1F", 7, 4)
    g, work = _boot_builder(sb)
    try:
        res = talk_nurse(g, answer="YES")
        # Retail `CalculatePlayerPartyCount()` counts occupied slots including Eggs
        require(res["heal_total"] == 3 and res["max_placed"] == 3, f"expected 3 balls with Egg in party: {res}")
        party = g.st()["party"]
        require(party[0]["hp"] == party[0]["max"] and party[0]["status"] == "None" and party[0]["pp"] == [15],
                f"Pikachu not healed: {party[0]}")
        require(party[1]["is_egg"] is True and party[1]["egg_steps"] == 11 and party[1]["friendship"] == 70,
                f"Egg state/cycles must remain untouched: {party[1]}")
        require(party[2]["hp"] == party[2]["max"] and party[2]["pp"] == [35],
                f"fainted Pidgeot not revived/restored: {party[2]}")
    finally:
        _close(g, work, "pc05")


@case("pc06-already-healthy-idempotent", "Nurse Joy: accepts an already 100%-healthy party on consecutive visits and increments USED_POKECENTER each time")
def pc06_already_healthy_idempotent():
    sb = SaveBuilder()
    sb.party_add("BULBASAUR", 20, moves=["VINE_WHIP", "TACKLE"])
    sb.party_add("SQUIRTLE", 20, moves=["WATER_GUN", "TACKLE"])
    sb.position("ViridianCity_PokemonCenter_1F", 7, 4)
    g, work = _boot_builder(sb)
    try:
        for expected_uses in (1, 2):
            res = talk_nurse(g, answer="YES")
            require(res["heal_total"] == 2 and res["max_placed"] == 2,
                    f"healthy party visit #{expected_uses} must still run machine: {res}")
            st = g.st()
            require(all(m["hp"] == m["max"] and m["status"] == "None" for m in st["party"]),
                    f"healthy party corrupted on visit #{expected_uses}: {st['party']}")
            require(st.get("pokecenter_uses") == expected_uses,
                    f"expected pokecenter_uses == {expected_uses}, got {st.get('pokecenter_uses')}")
    finally:
        _close(g, work, "pc06")


@case("pc07-respawn-entry-vs-decline-and-whiteout", "Entering Cerulean Center updates respawn even when declining Nurse; subsequent Whiteout respawns there with FRLG money loss")
def pc07_respawn_entry_vs_decline_and_whiteout():
    sb = SaveBuilder()
    sb.badges(0x01)  # 1 badge -> FRLG whiteout multiplier = 4 -> loss = Lv5 * 4 * 4 = ¥80
    sb.money(2000)
    sb.party_add("MAGIKARP", 5, moves=["SPLASH"], hp=1)
    sb.last_heal("PalletTown_PlayersHouse_1F", 8, 6)
    sb.position("CeruleanCity", 22, 20)
    g, work = _boot_builder(sb)
    try:
        p.face_and_press(g, "up", expect_map="CeruleanCity_PokemonCenter_1F")
        p.step_off_warp(g)
        talk_nurse(g, answer="NO")
        require(g.st()["party"][0]["hp"] == 1 and g.st().get("pokecenter_uses") == 0,
                "declining Nurse must leave Magikarp at 1 HP and 0 Center uses")
        p.leave_center(g)
        require(g.pos()[0] == "CeruleanCity", f"expected CeruleanCity outside Center: {g.pos()}")

        _step_into_route1_wild_battle(g, map_name="CeruleanCave_1F")
        for _ in range(1500):
            st = g.st()
            if st["mode"] == "overworld" and st["map"] == "CeruleanCity_PokemonCenter_1F" and not st.get("script") and not st.get("locked"):
                break
            g.tap("a", gap=4)
        st = g.st()
        require(st["map"] == "CeruleanCity_PokemonCenter_1F",
                f"OnTransition setrespawn must wake whiteout at Cerulean Center even after declining Nurse: {g.pos()}")
        require(st["party"][0]["hp"] == st["party"][0]["max"], f"whiteout must heal party: {st['party']}")
        require(st["money"] == 1920,
                f"FRLG whiteout money loss (Lv5 * 4 * 4 = ¥80) expected ¥1920, got ¥{st['money']}")
    finally:
        _close(g, work, "pc07")


@case("pc08-escalator-2f-roundtrip-and-save", "Pokémon Center 1F <-> 2F escalator roundtrip preserves party state, then 1F Nurse heal persists across START SAVE")
def pc08_escalator_2f_roundtrip_and_save():
    sb = SaveBuilder().postgame()
    sb.data["party"] = []
    sb.party_add("CHARIZARD", 40, moves=["FLAMETHROWER", "WING_ATTACK"], pp=[1, 0], hp=12, status="Burn")
    sb.position("ViridianCity_PokemonCenter_1F", 7, 4)
    g, work = _boot_builder(sb)
    try:
        p.enter_warp(g, (1, 6), "left", expect_map="ViridianCity_PokemonCenter_2F")
        mon_2f = g.st()["party"][0]
        require(mon_2f["hp"] == 12 and mon_2f["status"] == "Burn" and mon_2f["pp"] == [1, 0],
                f"escalator ride must not alter party state: {mon_2f}")
        p.enter_warp(g, (1, 6), "left", expect_map="ViridianCity_PokemonCenter_1F")
        talk_nurse(g, answer="YES")
        save_with_menu(g)
        g.close()

        g = Game(save_path=work / "save.json", cwd=work, automatic_repels=False)
        g.wait("control_ready", 400)
        st = g.st()
        mon = st["party"][0]
        require(mon["hp"] == mon["max"] and mon["status"] == "None" and mon["pp"] == [15, 35],
                f"healed party must persist across START SAVE & cold reload: {mon}")
        require(st.get("pokecenter_uses") == 1, f"pokecenter_uses must persist across reload: {st.get('pokecenter_uses')}")
    finally:
        _close(g, work, "pc08")


@case("pc09-special-lobbies-indigo-and-trainer-tower", "Special Center nurses: Indigo Plateau League lobby & Seven Island Trainer Tower lobby both heal full party")
def pc09_special_lobbies_indigo_and_trainer_tower():
    # 1. Indigo Plateau large lobby (Nurse at (13,10), stand (13,12))
    sb1 = SaveBuilder().postgame()
    sb1.data["party"] = []
    sb1.party_add("DRAGONITE", 60, moves=["OUTRAGE", "HYPER_BEAM"], pp=[0, 0], hp=0)
    sb1.party_add("GYARADOS", 55, moves=["SURF", "BITE"], pp=[1, 2], hp=14, status="Paralysis")
    sb1.position("IndigoPlateau_PokemonCenter_1F", 13, 13)
    g1, work1 = _boot_builder(sb1)
    try:
        res1 = talk_nurse(g1, stand=(13, 12), facing="up", answer="YES")
        require(res1["heal_total"] == 2 and res1["max_placed"] == 2, f"Indigo machine mismatch: {res1}")
        require(all(m["hp"] == m["max"] and m["status"] == "None" for m in g1.st()["party"]),
                f"Indigo Nurse did not fully heal party: {g1.st()['party']}")
        require(g1.st().get("pokecenter_uses") == 1, "Indigo Nurse must increment USED_POKECENTER")
    finally:
        shutil.rmtree(work1, ignore_errors=True)
        g1.close()

    # 2. Trainer Tower Lobby (`IsPlayerNotInTrainerTowerLobby == FALSE`, Nurse at (4,9), stand (4,11))
    sb2 = SaveBuilder().postgame()
    sb2.data["party"] = []
    sb2.party_add("STARMIE", 65, moves=["SURF", "PSYCHIC"], pp=[0, 1], hp=3, status="Freeze")
    sb2.var("VAR_TEMP_0", 1)
    sb2.position("TrainerTower_Lobby", 6, 11)
    g2, work2 = _boot_builder(sb2)
    try:
        res2 = talk_nurse(g2, stand=(4, 11), facing="up", answer="YES")
        require(res2["heal_total"] == 1 and res2["max_placed"] == 1, f"Trainer Tower machine mismatch: {res2}")
        mon = g2.st()["party"][0]
        require(mon["hp"] == mon["max"] and mon["status"] == "None" and mon["pp"] == [15, 10],
                f"Trainer Tower Nurse did not fully heal Starmie: {mon}")
        require(g2.st().get("pokecenter_uses") == 1, "Trainer Tower Nurse must increment USED_POKECENTER")
    finally:
        _close(g2, work2, "pc09")


@case("pc10-out-of-center-heals-vs-pokecenter", "Out-of-center heals (Pallet Mom & Pokémon Tower 5F Purified Zone) restore HP/PP/status without changing lastheal or USED_POKECENTER")
def pc10_out_of_center_heals_vs_pokecenter():
    # 1. Pallet Town Mom (`OutOfCenterPartyHeal`)
    sb1 = SaveBuilder()
    sb1.flag("FLAG_BEAT_RIVAL_IN_OAKS_LAB", True)
    sb1.party_add("CHARMANDER", 15, moves=["EMBER", "SCRATCH"], pp=[0, 1], pp_ups=[2, 0], hp=0)
    sb1.party_add("PIDGEY", 12, moves=["GUST"], pp=[0], hp=2, status="Poison")
    sb1.last_heal("ViridianCity_PokemonCenter_1F", 7, 4)
    sb1.position("PalletTown_PlayersHouse_1F", 8, 6)
    g1, work1 = _boot_builder(sb1)
    try:
        lastheal0 = g1.st().get("lastheal")
        p.walk(g1, 8, 5, tries=120)
        g1.face("up")
        texts = []
        g1.tap("a", gap=2)
        scene(g1, texts, [])
        st1 = g1.st()
        require("looking great" in " ".join(texts).lower() or "take care" in " ".join(texts).lower(),
                f"expected Mom post-heal dialogue: {texts}")
        require(st1["party"][0]["hp"] == st1["party"][0]["max"] and st1["party"][0]["pp"] == [35, 35],
                f"Mom heal must revive Charmander & restore PP-Up EMBER (25*1.4=35): {st1['party'][0]}")
        require(st1["party"][1]["hp"] == st1["party"][1]["max"] and st1["party"][1]["status"] == "None",
                f"Mom heal must cure Pidgey: {st1['party'][1]}")
        require(st1.get("pokecenter_uses") == 0, "Mom heal must NOT increment USED_POKECENTER")
        require(st1.get("lastheal") == lastheal0, "Mom heal must NOT overwrite lastheal")
    finally:
        g1.close()
        shutil.rmtree(work1, ignore_errors=True)

    # 2. Pokémon Tower 5F Purified Zone (`FADE_TO_WHITE` -> `HealPlayerParty` -> `VAR_TEMP_1` re-arm)
    sb2 = SaveBuilder().postgame()
    sb2.data["party"] = []
    sb2.party_add("GENGAR", 45, moves=["SHADOW_BALL", "PSYCHIC"], pp=[0, 0], hp=1, status="Burn")
    sb2.last_heal("CeruleanCity_PokemonCenter_1F", 7, 4)
    sb2.position("PokemonTower_5F", 9, 9)
    g2, work2 = _boot_builder(sb2)
    try:
        lastheal0 = g2.st().get("lastheal")
        p.walk(g2, 10, 9, tries=120)
        texts = []
        scene(g2, texts, [])
        st2 = g2.st()
        require("purified" in " ".join(texts).lower() and "healed" in " ".join(texts).lower(),
                f"expected Purified Zone text: {texts}")
        require(st2["party"][0]["hp"] == st2["party"][0]["max"]
                and st2["party"][0]["status"] == "None"
                and st2["party"][0]["pp"] == [15, 10],
                f"Purified Zone must restore HP/status/PP: {st2['party'][0]}")
        require(st2.get("pokecenter_uses") == 0 and st2.get("lastheal") == lastheal0,
                "Purified Zone must preserve pokecenter_uses==0 and lastheal")
    finally:
        _close(g2, work2, "pc10")


def run_selected(only_csv: str | None = None, artifacts: Path | None = None) -> tuple[int, int]:
    global ARTIFACTS_DIR
    ARTIFACTS_DIR = artifacts.resolve() if artifacts is not None else None
    only = {s.strip() for s in only_csv.split(",") if s.strip()} if only_csv else None
    passed = 0
    failed = 0
    t0 = time.monotonic()
    for cid, desc, fn in CASES:
        short = cid.split("-", 1)[0]
        if only and cid not in only and short not in only:
            continue
        print(f"== {cid}: {desc}", flush=True)
        c0 = time.monotonic()
        try:
            fn()
            print(f"   PASS ({time.monotonic() - c0:.1f}s)", flush=True)
            passed += 1
        except Exception as exc:
            print(f"   FAIL ({time.monotonic() - c0:.1f}s): {type(exc).__name__}: {exc}", flush=True)
            failed += 1
    total = passed + failed
    print(f"\nPOKECENTER {passed}/{total} PASS in {time.monotonic() - t0:.1f}s", flush=True)
    return passed, failed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", action="store_true", help="List all Pokémon Center regression cases")
    ap.add_argument("--only", help="Comma-separated case IDs or short prefixes (e.g. pc01,pc04)")
    ap.add_argument("--artifacts", type=Path, help="Optional directory to capture evidence screenshots")
    args = ap.parse_args()

    if args.list:
        for cid, desc, _ in CASES:
            print(f"{cid:44s} {desc}")
        return 0

    _, failed = run_selected(args.only, args.artifacts)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
