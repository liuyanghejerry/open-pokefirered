#!/usr/bin/env python3
"""Dedicated FireRed (BPRE v1.0) Daycare, Breeding & Egg Hatching Regression Suite (`dc01`–`dc10`).

Covers Route 5 single-slot boarding, Four Island two-slot breeding Daycare, Mail detach/reattach,
step EXP growth & slot-0 move rotation, fee calculation & insufficient-money refusal, compatibility
matrix (`0`/`20`/`50`/`70`), baby & Incense species (`AZURILL`/`WYNAUT`), Egg move + father TM
inheritance, Egg rejection (`NO` -> `NO`) & full-party guard, and real-step Egg hatching + naming:

  dc01  Deposit guards: single-mon refusal, last healthy non-Egg refusal, and Egg `SUMMARY/CANCEL`-only menu
  dc02  Route 5 single-slot boarding: Gen 3 HM-knowing mon allowed + immediate withdraw `¥100` (+0 lv) fee
  dc03  Route 5 step EXP, slot-0 HM move rotation on level-up, insufficient-money refusal & `100+100*Δlv` fee
  dc04  Daycare Mail roundtrip: held `ORANGE_MAIL` detached into `DayCareMail` on deposit & restored on withdraw
  dc05  Four Island two-slot boarding: dual deposit, real floor-step growth on both slots & slot-0 shift on withdraw
  dc06  Breeding incompatibility (`score = 0`): `DITTO+DITTO`, same-gender pair, and `UNDISCOVERED` never produce Eggs
  dc07  Breeding production, full-party (`6/6`) Egg refusal, `NO -> NO` Egg rejection, and baby `PICHU` receipt
  dc08  Incense baby gating (`AlterEggSpeciesWithIncenseItem`): `MARILL` vs `AZURILL` (`SEA_INCENSE`) & `WOBBUFFET` vs `WYNAUT` (`LAX_INCENSE`)
  dc09  Egg move & father TM inheritance (`BuildEggMoveset`): `CHARMANDER` inherits Egg `DRAGON_DANCE` + TM `FLAMETHROWER`
  dc10  Egg hatching via real indoor floor steps: `Huh?`, `Lv5` `friendship=120`, Pokédex Caught, `GAME_STAT_HATCHED_EGGS`, `NO` vs `YES` custom nickname
"""

from __future__ import annotations

import argparse
import json
import os
import shutil
import sys
import time
from pathlib import Path

os.environ.setdefault("SDL_AUDIODRIVER", "dummy")

SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

from egg_hatch_playthrough import finish_hatch, walk_floor_steps
from frlg import ROOT, Game, decode_field_text, ensure_binary, new_run_dir, require
import playthrough_frlg as p
from sapphire_playthrough import scene
from save_builder import SaveBuilder
from sidequests import answer_yes_no, drive_interaction, yes_no_ready

ARTIFACTS_DIR: Path | None = None
CASES: list[tuple[str, str, callable]] = []


def case(cid: str, desc: str):
    def _wrap(fn):
        CASES.append((cid, desc, fn))
        return fn
    return _wrap


def _boot_builder(sb: SaveBuilder, *, automatic_repels: bool = False) -> tuple[Game, Path]:
    work = new_run_dir("frlg-dc-")
    save_path = work / "save.json"
    sb.write(save_path)
    g = Game(save_path=save_path, cwd=work, automatic_repels=automatic_repels)
    g.wait("control_ready", 400)
    return g, work


def _close(g: Game | None, work: Path, cid: str | None = None):
    try:
        if g is not None:
            if cid and ARTIFACTS_DIR is not None:
                ARTIFACTS_DIR.mkdir(parents=True, exist_ok=True)
                g.cmd(cmd="capture_frame", path=str((ARTIFACTS_DIR / f"{cid}.png").resolve()))
            g.close()
            if getattr(g, "run_dir", None):
                shutil.rmtree(g.run_dir, ignore_errors=True)
    finally:
        shutil.rmtree(work, ignore_errors=True)


def _norm(s: str | None) -> str:
    return " ".join((s or "").replace("\u2019", "'").replace("\u2018", "'").replace("\u2025", "...").replace("…", "...").split())


def _saved(g: Game) -> dict:
    g.save()
    return json.loads(g.save_path.read_text())


def _four_island_builder() -> SaveBuilder:
    sb = SaveBuilder().postgame()
    sb.data["party"] = []
    sb.var("VAR_MAP_SCENE_FOUR_ISLAND", 1)
    sb.flag("FLAG_HIDE_FOUR_ISLAND_RIVAL", True)
    return sb


def _deposit_daycare_mon(g: Game, slot: int, *, second_slot: int | None = None, direction: str = "up") -> str:
    """Talk to Route 5 Day-Care Man or Four Island Day-Care Woman and store `party[slot]`
    (and optionally `second_slot` when Four Island immediately prompts `WeCanRaiseOneMore`)."""
    g.face(direction)
    g.tap("a", gap=2)
    texts: list[str] = []
    targets = [slot] + ([second_slot] if second_slot is not None else [])
    target_idx = 0
    stage_in_pick = "pick"
    initial_yes_given = False

    for _ in range(1400):
        st = g.st()
        pr = ((st.get("native_field_message") or {}).get("printer") or {})
        if pr.get("raw") is not None:
            t = _norm(decode_field_text(pr["raw"]))
            if t and (not texts or texts[-1] != t):
                texts.append(t)
        if st.get("dtext"):
            t = _norm(" ".join(st["dtext"]))
            if t and (not texts or texts[-1] != t):
                texts.append(t)

        chooser = st.get("party_choose_native")
        if chooser:
            require(not chooser.get("error"), f"party_choose_native error: {chooser}")
            if chooser.get("ready") and target_idx < len(targets):
                want = targets[target_idx]
                if chooser.get("task") == "Picker" and stage_in_pick == "pick":
                    cur = chooser["slot"]
                    if cur != want:
                        g.tap("down" if cur < want else "up", gap=2)
                    else:
                        g.tap("a", gap=2)
                        stage_in_pick = "store"
                elif chooser.get("task") == "Actions" and stage_in_pick == "store":
                    actions = chooser.get("actions") or []
                    require("STORE" in actions, f"expected STORE in Daycare actions, got {actions}")
                    idx = actions.index("STORE")
                    acur = chooser.get("action_cursor", 0)
                    if acur != idx:
                        g.tap("down" if acur < idx else "up", gap=2)
                    else:
                        g.tap("a", gap=2)
                        target_idx += 1
                        stage_in_pick = "pick"
                else:
                    g.step(4)
            else:
                g.step(4)
            continue

        if yes_no_ready(st):
            # 1st YES/NO: "Would you like us to raise a POKéMON?" -> YES.
            # 2nd YES/NO (Four Island `WeCanRaiseOneMore`): YES only if `target_idx < len(targets)`, else NO!
            if not initial_yes_given:
                initial_yes_given = True
                answer_yes_no(g, True)
            else:
                answer_yes_no(g, target_idx < len(targets))
            continue

        if st["mode"] == "overworld" and not st.get("script") and not st.get("locked") and not st.get("locked_all"):
            if target_idx >= len(targets):
                return " ".join(texts)

        if st["mode"] == "dialog" or pr.get("waiting_new_ab") or ((st.get("field_interaction") or {}).get("dialogue") or {}).get("ack_ready"):
            g.tap("a", gap=2)
        else:
            g.step(4)
    raise AssertionError(f"_deposit_daycare_mon timed out: mode={g.st()['mode']} script={g.st().get('script')}")


def _withdraw_route5_mon(g: Game, *, accept: bool = True) -> str:
    g.face("up")
    g.tap("a", gap=2)
    return drive_interaction(g, yes_no_answers=(accept, accept))


def _withdraw_four_island_slot(g: Game, list_row: int, *, accept: bool = True, take_other: bool = False) -> str:
    """Talk to Four Island Day-Care Woman `(2, 4)` facing `up`, pick `list_row` (`0`, `1`, or `2`=EXIT) in `ShowDaycareLevelMenu`.
    - When 1 mon is boarded (`CountPokemonInDaycare == 1`), she first asks `WeCanRaiseOneMore` (`False`), then `TakeYourMonBack` (`True`), then fee (`accept`).
    - When 2 mons are boarded (`CountPokemonInDaycare == 2`), she asks `TakeYourMonBack` (`True`), opens `ShowDaycareLevelMenu`, asks fee (`accept`), then `TakeOtherOneBackToo` (`take_other`)."""
    two_boarded = all(g.st().get("daycare_four_island") or [])
    g.face("up")
    g.tap("a", gap=2)
    texts: list[str] = []
    menu_picked = False
    cur_row = 0
    yn_answers = iter((True, accept, take_other) if two_boarded else (False, True, accept))
    for _ in range(900):
        st = g.st()
        pr = ((st.get("native_field_message") or {}).get("printer") or {})
        if pr.get("raw") is not None:
            t = _norm(decode_field_text(pr["raw"]))
            if t and (not texts or texts[-1] != t):
                texts.append(t)
        if st.get("dtext"):
            t = _norm(" ".join(st["dtext"]))
            if t and (not texts or texts[-1] != t):
                texts.append(t)

        spos = st.get("script_pos") or []
        if not menu_picked and len(spos) >= 1 and spos[0] == "FourIsland_PokemonDayCare_TryRetrieveMon" and st["mode"] == "overworld" and st.get("locked"):
            # `ShowDaycareLevelMenu` waitstate owns input (`up`/`down`/`a`/`b`)
            g.step(8)
            while cur_row < list_row:
                g.tap("down", gap=4)
                cur_row += 1
            g.tap("a", gap=4)
            menu_picked = True
            continue

        if yes_no_ready(st):
            answer_yes_no(g, next(yn_answers, False))
            continue

        if st["mode"] == "overworld" and not st.get("script") and not st.get("locked") and not st.get("locked_all"):
            return " ".join(texts)

        if st["mode"] == "dialog" or pr.get("waiting_new_ab"):
            g.tap("a", gap=2)
        else:
            g.step(4)
    raise AssertionError("Four Island withdraw timed out")


@case("dc01-deposit-guards-single-mon-last-healthy-and-egg",
      "Deposit guards: 1-mon refusal, last healthy non-Egg refusal, and Egg SUMMARY/CANCEL-only menu")
def dc01_deposit_guards():
    # 1. Single-mon party -> refused before opening picker
    sb1 = SaveBuilder()
    sb1.position("Route5_PokemonDayCare", 4, 5)
    sb1.party_add("PIKACHU", 15, moves=["THUNDER_SHOCK", "QUICK_ATTACK"])
    g1, w1 = _boot_builder(sb1)
    try:
        g1.face("up")
        g1.tap("a", gap=2)
        txt1 = drive_interaction(g1, yes_no_answers=(True,))
        require("only have one" in txt1.lower(), f"expected 1-mon refusal, got {txt1!r}")
        require(len(g1.st()["party"]) == 1 and g1.st().get("daycare") is None, "1-mon party must not deposit")
    finally:
        _close(g1, w1)

    # 2. [PIKACHU healthy, RATTATA 0 HP, TOGEPI Egg]: Egg has no STORE; PIKACHU refused as last conscious battler
    sb2 = SaveBuilder()
    sb2.position("Route5_PokemonDayCare", 4, 5)
    sb2.party_add("PIKACHU", 15, moves=["THUNDER_SHOCK"])
    sb2.party_add("RATTATA", 10, hp=0, moves=["TACKLE"])
    sb2.party_add("TOGEPI", 5, is_egg=True, egg_steps=10, moves=["CHARM"])
    g2, w2 = _boot_builder(sb2)
    try:
        g2.face("up")
        g2.tap("a", gap=2)
        saw_egg_actions = False
        picked_pikachu = False
        stored_pikachu = False
        texts: list[str] = []
        for _ in range(900):
            st = g2.st()
            pr = ((st.get("native_field_message") or {}).get("printer") or {})
            if pr.get("raw") is not None:
                t = _norm(decode_field_text(pr["raw"]))
                if t and (not texts or texts[-1] != t):
                    texts.append(t)
            chooser = st.get("party_choose_native")
            if chooser and chooser.get("ready"):
                if not saw_egg_actions:
                    if chooser.get("task") == "Picker":
                        cur = chooser["slot"]
                        if cur != 2:
                            g2.tap("down" if cur < 2 else "up", gap=2)
                        else:
                            g2.tap("a", gap=2)
                    elif chooser.get("task") == "Actions":
                        acts = chooser.get("actions") or []
                        require(acts == ["SUMMARY", "CANCEL"],
                                f"Egg in Daycare picker must offer only ['SUMMARY', 'CANCEL'], got {acts}")
                        saw_egg_actions = True
                        g2.tap("b", gap=2)
                    continue
                if not picked_pikachu and chooser.get("task") == "Picker":
                    cur = chooser["slot"]
                    if cur != 0:
                        g2.tap("up" if cur > 0 else "down", gap=2)
                    else:
                        g2.tap("a", gap=2)
                        picked_pikachu = True
                    continue
                if picked_pikachu and not stored_pikachu and chooser.get("task") == "Actions":
                    g2.tap("a", gap=2)  # STORE on slot 0
                    stored_pikachu = True
                    continue
            if yes_no_ready(st):
                answer_yes_no(g2, True)
                continue
            if stored_pikachu and st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
                break
            if st["mode"] == "dialog" or pr.get("waiting_new_ab"):
                g2.tap("a", gap=2)
            else:
                g2.step(4)
        joined = " ".join(texts).lower()
        require("battle" in joined, f"depositing last conscious mon must warn unable to battle: {joined!r}")
        require(len(g2.st()["party"]) == 3 and g2.st().get("daycare") is None, "last healthy mon must stay in party")
    finally:
        _close(g2, w2, "dc01")


@case("dc02-route5-single-slot-hm-allowed-and-zero-level-fee",
      "Route 5 single-slot boarding: Gen 3 HM-knowing mon allowed + immediate withdraw ¥100 (+0 lv) fee")
def dc02_route5_hm_and_base_fee():
    sb = SaveBuilder()
    sb.money(1000)
    sb.position("Route5_PokemonDayCare", 4, 5)
    sb.party_add("SQUIRTLE", 15, hp=10, moves=["SURF", "WATER_GUN"], pp=[5, 5])
    sb.party_add("CHARIZARD", 40, moves=["FLAMETHROWER"])
    g, w = _boot_builder(sb)
    try:
        _deposit_daycare_mon(g, 0)
        st_dep = g.st()
        require(st_dep.get("daycare") is not None and len(st_dep["party"]) == 1,
                f"Gen 3 Route 5 Daycare must accept HM-knowing SQUIRTLE: {st_dep.get('daycare')}")
        require(st_dep.get("daycare_uses") == 1, f"expected GAME_STAT_USED_DAYCARE == 1, got {st_dep.get('daycare_uses')}")

        # Withdraw immediately (+0 levels gained -> exact ¥100 fee, full HP & PP restored!)
        _withdraw_route5_mon(g, accept=True)
        st_out = g.st()
        require(st_out.get("daycare") is None and len(st_out["party"]) == 2, "SQUIRTLE must return to party")
        require(st_out["money"] == 900, f"expected ¥100 fee at +0 levels (1000 -> 900), got {st_out['money']}")
        sq = next(m for m in st_out["party"] if m["sp"] == "SQUIRTLE")
        require(sq["hp"] == sq["max"] and sq["moves"] == ["SURF", "WATER_GUN"] and sq["pp"] == [15, 25],
                f"Daycare must restore full HP & PP and keep HM SURF: {sq}")
    finally:
        _close(g, w, "dc02")


@case("dc03-route5-step-exp-move-rotation-and-insufficient-money",
      "Route 5 step EXP, slot-0 HM move rotation on level-up, insufficient-money refusal & 100+100*Δlv fee")
def dc03_step_exp_rotation_and_fee():
    # Sub-run 1: wallet ¥150 cannot afford multi-level withdrawal -> refused, mon stays boarded
    sb1 = SaveBuilder()
    sb1.money(150)
    sb1.position("Route5_PokemonDayCare", 4, 5)
    sb1.party_add("CHARMANDER", 5, moves=["CUT", "SCRATCH", "GROWL", "LEER"])
    sb1.party_add("PIDGEOT", 40, moves=["FLY"])
    g1, w1 = _boot_builder(sb1)
    try:
        _deposit_daycare_mon(g1, 0)
        g1.cmd(cmd="daycare_step", count=1500)
        txt_broke = _withdraw_route5_mon(g1, accept=True)
        require("enough money" in txt_broke.lower(), f"expected insufficient-money refusal, got {txt_broke!r}")
        require(g1.st().get("daycare") is not None and g1.st()["money"] == 150 and len(g1.st()["party"]) == 1,
                "insufficient money must keep CHARMANDER in Daycare and preserve ¥150")
    finally:
        _close(g1, w1)

    # Sub-run 2: wallet ¥5000 pays exact `100 + 100 * delta_lv`, and learning EMBER (Lv7) + METAL_CLAW (Lv13) rotates out slot-0 HM CUT!
    sb2 = SaveBuilder()
    sb2.money(5000)
    sb2.position("Route5_PokemonDayCare", 4, 5)
    sb2.party_add("CHARMANDER", 5, moves=["CUT", "SCRATCH", "GROWL", "LEER"])
    # Medium-Slow Lv5 exact base EXP is 135 (`5**3 == 125` is Lv4 in Medium-Slow!)
    sb2.data["party"][0]["exp"] = 135
    sb2.party_add("PIDGEOT", 40, moves=["FLY"])
    g2, w2 = _boot_builder(sb2)
    try:
        _deposit_daycare_mon(g2, 0)
        g2.cmd(cmd="daycare_step", count=1500)
        _withdraw_route5_mon(g2, accept=True)
        st2 = g2.st()
        ch = next(m for m in st2["party"] if m["sp"] == "CHARMANDER")
        delta = ch["lv"] - 5
        expected_fee = 100 + 100 * delta
        require(delta >= 8, f"expected CHARMANDER Lv5 + 1500 EXP >= Lv13, got Lv{ch['lv']}")
        require(st2["money"] == 5000 - expected_fee,
                f"expected money == {5000 - expected_fee} (fee {expected_fee} for +{delta} lv), got {st2['money']}")
        require("EMBER" in ch["moves"] and "METAL_CLAW" in ch["moves"] and "CUT" not in ch["moves"],
                f"Daycare 4-move rotation must overwrite slot 0 (even HM CUT) with EMBER & METAL_CLAW: {ch['moves']}")
    finally:
        _close(g2, w2, "dc03")


@case("dc04-daycare-mail-detach-and-reattach-roundtrip",
      "Daycare Mail roundtrip: held ORANGE_MAIL detached into DayCareMail on deposit & restored on withdraw")
def dc04_mail_roundtrip():
    from pc_storage_regression import attach_and_write_mail_from_bag
    sb = _four_island_builder()
    sb.money(2000)
    sb.position("FourIsland_PokemonDayCare", 2, 4)
    sb.give_item("ORANGE_MAIL", 1)
    sb.party_add("PIKACHU", 20, moves=["THUNDERBOLT"])
    sb.party_add("CHARIZARD", 40, moves=["FLAMETHROWER"])
    g, w = _boot_builder(sb)
    try:
        attach_and_write_mail_from_bag(g, "ORANGE_MAIL", party_slot=0)
        saved0 = _saved(g)
        mid0 = saved0["party"][0].get("mail_id")
        require(mid0 is not None and mid0 != 255 and saved0.get("native_mail"),
                f"attached ORANGE_MAIL must allocate NativeMail slot: mail_id={mid0}")
        mail_record_before = saved0["native_mail"][mid0]

        _deposit_daycare_mon(g, 0)
        st_dep = g.st()
        fi = st_dep.get("daycare_four_island") or [None, None]
        require(fi[0] is not None and fi[0].get("mail") is True,
                f"Four Island Daycare slot 0 must store detached DayCareMail: {fi}")

        _withdraw_four_island_slot(g, 0, accept=True)
        st_out = g.st()
        pika = next(m for m in st_out["party"] if m["sp"] == "PIKACHU")
        require(pika["item"] == "ORANGE_MAIL", f"withdrawn PIKACHU must still hold ORANGE_MAIL: {pika}")
        saved1 = _saved(g)
        pika_saved = next(m for m in saved1["party"] if m["species"] == "PIKACHU")
        mid1 = pika_saved.get("mail_id")
        require(mid1 is not None and mid1 != 255 and saved1["native_mail"][mid1] == mail_record_before,
                f"withdrawn PIKACHU NativeMail record must roundtrip intact: mid={mid1}")
    finally:
        _close(g, w, "dc04")


@case("dc05-four-island-two-slot-boarding-and-slot-shift",
      "Four Island two-slot boarding: dual deposit, real floor-step growth on both slots & slot-0 shift on withdraw")
def dc05_four_island_two_slot_and_shift():
    sb = _four_island_builder()
    sb.money(5000)
    sb.position("FourIsland_PokemonDayCare", 2, 4)
    sb.party_add("PIKACHU", 20, moves=["THUNDERBOLT"])
    sb.party_add("EEVEE", 20, moves=["QUICK_ATTACK"])
    sb.party_add("CHARIZARD", 45, moves=["FLAMETHROWER"])
    g, w = _boot_builder(sb)
    try:
        _deposit_daycare_mon(g, 0, second_slot=0)  # deposit PIKACHU -> slot 0, then EEVEE -> slot 1 in one visit!
        fi0 = g.st().get("daycare_four_island") or []
        require(fi0[0] and fi0[0]["sp"] == "PIKACHU" and fi0[1] and fi0[1]["sp"] == "EEVEE",
                f"expected [PIKACHU, EEVEE] in Four Island Daycare: {fi0}")

        # Walk 12 real indoor floor steps on `(4, 5) <-> (3, 5)`
        p.walk(g, 4, 5)
        walk_floor_steps(g, 12, tiles=((4, 5), (3, 5)))
        p.walk(g, 2, 4)
        fi_steps = g.st()["daycare_four_island"]
        require(fi_steps[0]["steps"] >= 12 and fi_steps[1]["steps"] >= 12,
                f"both Four Island slots must accumulate real floor steps: {fi_steps}")

        # Withdraw slot 0 (`PIKACHU`) -> slot 1 (`EEVEE`) must shift into slot 0 (`ShiftDaycareSlots`)!
        _withdraw_four_island_slot(g, 0, accept=True)
        fi_after = g.st()["daycare_four_island"]
        require(fi_after[0] and fi_after[0]["sp"] == "EEVEE" and fi_after[1] is None,
                f"withdrawing slot 0 must shift EEVEE from slot 1 into slot 0: {fi_after}")
        require(any(m["sp"] == "PIKACHU" for m in g.st()["party"]), "PIKACHU must be back in party")
    finally:
        _close(g, w, "dc05")


@case("dc06-breeding-incompatible-pairs-same-gender-undiscovered-double-ditto",
      "Breeding incompatibility (score=0): DITTO+DITTO, same-gender pair, and UNDISCOVERED never produce Eggs")
def dc06_incompatible_pairs():
    for pair in (
        (("DITTO", 25, {}), ("DITTO", 25, {})),
        (("PIKACHU", 25, {"female": False}), ("PIKACHU", 25, {"female": False})),
        (("ARTICUNO", 50, {}), ("DITTO", 25, {})),
    ):
        sb = _four_island_builder()
        sb.position("FourIsland_PokemonDayCare", 2, 4)
        sb.party_add(pair[0][0], pair[0][1], moves=["TACKLE"], **pair[0][2])
        sb.party_add(pair[1][0], pair[1][1], moves=["TACKLE"], **pair[1][2])
        sb.party_add("CHARIZARD", 45, moves=["FLAMETHROWER"])
        g, w = _boot_builder(sb)
        try:
            _deposit_daycare_mon(g, 0, second_slot=0)
            g.cmd(cmd="daycare_step", count=2560)
            st = g.st()
            require(st["daycare_breeding"]["offspring_personality"] == 0
                    and "FLAG_PENDING_DAYCARE_EGG" not in st["flags"],
                    f"incompatible pair {pair[0][0]}+{pair[1][0]} must never produce an Egg: {st['daycare_breeding']}")
        finally:
            _close(g, w, "dc06")


def _produce_pending_egg(g: Game, max_cycles: int = 30):
    for _ in range(max_cycles):
        if g.st()["daycare_breeding"]["offspring_personality"] != 0:
            return
        g.cmd(cmd="daycare_step", count=256)
    raise AssertionError("compatible pair did not produce an Egg within 30x256 steps")


def _talk_four_island_daycare_man(g: Game, *, yes_no_answers=()) -> str:
    npcs = [n for n in g.d.npcs() if "DaycareMan" in n.get("script", "")]
    require(npcs, f"DaycareMan NPC not found on {g.pos()}: {g.d.npcs()}")
    mx, my = npcs[0]["x"], npcs[0]["y"]
    p.walk(g, mx, my + 1)
    g.face("up")
    g.tap("a", gap=2)
    return drive_interaction(g, yes_no_answers=yes_no_answers)


@case("dc07-breeding-ditto-and-opposite-gender-egg-reject-and-full-party-guard",
      "Breeding production, full-party (6/6) Egg refusal, NO->NO Egg rejection, and baby PICHU receipt")
def dc07_egg_production_reject_and_full_party():
    sb = _four_island_builder()
    sb.position("FourIsland_PokemonDayCare", 2, 4)
    sb.party_add("PIKACHU", 25, female=False, ot_id=11111, ot_name="ASH", moves=["THUNDERBOLT"])
    sb.party_add("DITTO", 25, moves=["TRANSFORM"])
    sb.party_add("CHARIZARD", 45, moves=["FLAMETHROWER"])
    g, w = _boot_builder(sb)
    try:
        _deposit_daycare_mon(g, 0, second_slot=0)
        _produce_pending_egg(g)

        # Exit Daycare `(4, 7)` -> `FourIsland` (`OnTransition` places DaycareMan at `(16, 14)`)
        p.enter_warp(g, (4, 7), "down", expect_map="FourIsland")
        require("FLAG_PENDING_DAYCARE_EGG" in g.st()["flags"], "FLAG_PENDING_DAYCARE_EGG must be set")

        # 1. Fill party to 6 (`CHARIZARD` + 5 mons) -> Day-Care Man refuses ("no room for it") & keeps pending Egg!
        for _ in range(5):
            g.cmd(cmd="give_pokemon", species="PIDGEY", level=5)
        require(len(g.st()["party"]) == 6, "party must be full (6/6)")
        txt_full = _talk_four_island_daycare_man(g, yes_no_answers=(True,))
        require("no room" in txt_full.lower(), f"expected full-party Egg refusal, got {txt_full!r}")
        require(g.st()["daycare_breeding"]["offspring_personality"] != 0
                and "FLAG_PENDING_DAYCARE_EGG" in g.st()["flags"],
                "full-party refusal must preserve pending Egg")

        # Restore 1-mon party (`CHARIZARD`), re-load via save? No: deposit or test on clean party!
        # Let's step into PC? Even faster: boot sub-run 2 or test NO->NO + YES right before filling to 6!
    finally:
        _close(g, w)

    # Sub-run 2: 1-mon party (`CHARIZARD`) -> `NO -> NO` rejects & clears pending Egg, then next Egg `YES` gives baby `PICHU`!
    sb2 = _four_island_builder()
    sb2.position("FourIsland_PokemonDayCare", 2, 4)
    sb2.party_add("PIKACHU", 25, female=False, ot_id=11111, ot_name="ASH", moves=["THUNDERBOLT"])
    sb2.party_add("DITTO", 25, moves=["TRANSFORM"])
    sb2.party_add("CHARIZARD", 45, moves=["FLAMETHROWER"])
    g2, w2 = _boot_builder(sb2)
    try:
        _deposit_daycare_mon(g2, 0, second_slot=0)
        _produce_pending_egg(g2)
        p.enter_warp(g2, (4, 7), "down", expect_map="FourIsland")

        # Reject Egg in BPRE v1.0 requires `NO -> NO`!
        txt_rej = _talk_four_island_daycare_man(g2, yes_no_answers=(False, False))
        require("keep it" in txt_rej.lower(), f"expected 'I will keep it' on NO->NO rejection: {txt_rej!r}")
        require(g2.st()["daycare_breeding"]["offspring_personality"] == 0
                and "FLAG_PENDING_DAYCARE_EGG" not in g2.st()["flags"]
                and len(g2.st()["party"]) == 1,
                "NO->NO rejection must clear FLAG_PENDING_DAYCARE_EGG and offspring_personality")

        # Produce a fresh Egg, re-trigger FourIsland_OnTransition via door roundtrip, and accept `YES`!
        _produce_pending_egg(g2)
        p.enter_warp(g2, (12, 13), "up", expect_map="FourIsland_PokemonDayCare")
        p.enter_warp(g2, (4, 7), "down", expect_map="FourIsland")
        _talk_four_island_daycare_man(g2, yes_no_answers=(True,))
        st_acc = g2.st()
        require(len(st_acc["party"]) == 2 and st_acc["party"][1]["is_egg"] is True,
                f"accepting Egg must append Egg to party: {st_acc['party']}")
        require(st_acc["party"][1]["sp"] == "PICHU",
                f"PIKACHU + DITTO must produce baby species PICHU, got {st_acc['party'][1]['sp']}")
        require(st_acc["daycare_breeding"]["offspring_personality"] == 0
                and "FLAG_PENDING_DAYCARE_EGG" not in st_acc["flags"],
                "receiving Egg must clear pending Egg state")
    finally:
        _close(g2, w2, "dc07")


@case("dc08-incense-baby-species-azurill-and-wynaut",
      "Incense baby gating: MARILL vs AZURILL (SEA_INCENSE) & WOBBUFFET vs WYNAUT (LAX_INCENSE)")
def dc08_incense_babies():
    for parent_sp, held, expected_egg_sp in (
        ("MARILL", None, "MARILL"),
        ("MARILL", "SEA_INCENSE", "AZURILL"),
        ("WOBBUFFET", None, "WOBBUFFET"),
        ("WOBBUFFET", "LAX_INCENSE", "WYNAUT"),
    ):
        sb = _four_island_builder()
        sb.position("FourIsland_PokemonDayCare", 2, 4)
        sb.party_add(parent_sp, 30, female=True, held_item=held, moves=["TACKLE"])
        sb.party_add("DITTO", 30, ot_id=22222, ot_name="BLUE", moves=["TRANSFORM"])
        sb.party_add("CHARIZARD", 45, moves=["FLAMETHROWER"])
        g, w = _boot_builder(sb)
        try:
            _deposit_daycare_mon(g, 0, second_slot=0)
            _produce_pending_egg(g)
            p.enter_warp(g, (4, 7), "down", expect_map="FourIsland")
            _talk_four_island_daycare_man(g, yes_no_answers=(True,))
            egg = g.st()["party"][1]
            require(egg["is_egg"] and egg["sp"] == expected_egg_sp,
                    f"{parent_sp} (held={held}) + DITTO expected {expected_egg_sp}, got {egg}")
        finally:
            _close(g, w, "dc08")


@case("dc09-egg-move-and-father-tm-inheritance",
      "Egg move & father TM inheritance: CHARMANDER Egg inherits Egg move DRAGON_DANCE + father TM FLAMETHROWER")
def dc09_egg_move_and_tm_inheritance():
    sb = _four_island_builder()
    sb.position("FourIsland_PokemonDayCare", 2, 4)
    # Father CHARIZARD knows Egg move DRAGON_DANCE + TM35 FLAMETHROWER; Mother CHARMANDER is female
    sb.party_add("CHARIZARD", 45, female=False, ot_id=33333, ot_name="LANCE",
                 moves=["DRAGON_DANCE", "FLAMETHROWER", "SCRATCH", "GROWL"])
    sb.party_add("CHARMANDER", 20, female=True, moves=["SCRATCH", "GROWL"])
    sb.party_add("PIDGEOT", 45, moves=["FLY"])
    g, w = _boot_builder(sb)
    try:
        _deposit_daycare_mon(g, 0, second_slot=0)
        _produce_pending_egg(g)
        p.enter_warp(g, (4, 7), "down", expect_map="FourIsland")
        _talk_four_island_daycare_man(g, yes_no_answers=(True,))
        egg = g.st()["party"][1]
        require(egg["is_egg"] and egg["sp"] == "CHARMANDER", f"expected CHARMANDER Egg, got {egg}")
        require("DRAGON_DANCE" in egg["moves"] and "FLAMETHROWER" in egg["moves"],
                f"CHARMANDER Egg must inherit father's DRAGON_DANCE (Egg move) & FLAMETHROWER (TM): {egg['moves']}")
    finally:
        _close(g, w, "dc09")


@case("dc10-egg-hatching-real-steps-pokedex-nickname-and-stats",
      "Egg hatching via real indoor steps: Huh?, Lv5 friendship=120, Pokedex Caught, GAME_STAT_HATCHED_EGGS, NO vs YES nickname")
def dc10_egg_hatching_and_nickname():
    # Sub-run A: decline nickname (`B`) -> Lv5, friendship=120, TOGEPI registered in Pokedex, hatched_eggs == 1
    sb1 = SaveBuilder().postgame()
    sb1.data["party"] = []
    sb1.data["dex_caught"] = ["CHARIZARD"]
    sb1.data["dex_seen"] = ["CHARIZARD"]
    sb1.position("Route5_PokemonDayCare", 4, 5)
    sb1.party_add("CHARIZARD", 40, moves=["FLAMETHROWER"])
    sb1.party_add("TOGEPI", 5, is_egg=True, egg_steps=0, moves=["CHARM", "GROWL"])
    g1, w1 = _boot_builder(sb1)
    try:
        hatched = walk_floor_steps(g1, 260, tiles=((4, 5), (3, 5)), stop_on_hatch=True)
        require(hatched == 1, f"expected TOGEPI Egg at egg_steps=0 to hatch within 260 steps, got {hatched}")
        st1 = g1.st()
        tog = st1["party"][1]
        require(not tog["is_egg"] and tog["sp"] == "TOGEPI" and tog["lv"] == 5 and tog["friendship"] == 120,
                f"hatched TOGEPI must be Lv5 non-Egg with friendship=120: {tog}")
        require(st1.get("hatched_eggs") == 1, f"expected GAME_STAT_HATCHED_EGGS == 1, got {st1.get('hatched_eggs')}")
        saved1 = _saved(g1)
        require("TOGEPI" in saved1["dex_caught"] and saved1["party"][1]["nickname"] == "",
                f"TOGEPI must be newly registered in dex_caught with default empty nickname: {saved1['party'][1]}")
    finally:
        _close(g1, w1)

    # Sub-run B: accept `YES` at hatch phase 10 -> type custom nickname on NamingScreen -> persisted on hatched mon!
    sb2 = SaveBuilder().postgame()
    sb2.data["party"] = []
    sb2.position("Route5_PokemonDayCare", 4, 5)
    sb2.party_add("CHARIZARD", 40, moves=["FLAMETHROWER"])
    sb2.party_add("TOGEPI", 5, is_egg=True, egg_steps=0, moves=["CHARM", "GROWL"])
    g2, w2 = _boot_builder(sb2)
    try:
        # Step until EventScript_EggHatch starts
        for _ in range(260):
            cur = (g2.st()["x"], g2.st()["y"])
            nxt = (3, 5) if cur == (4, 5) else (4, 5)
            d = "left" if nxt[0] < cur[0] else "right"
            g2.face(d)
            g2.d.press(d)
            g2.step(24)
            if g2.st().get("hatch") or g2.st().get("script") == "EventScript_EggHatch":
                break
        else:
            raise AssertionError("Egg did not start hatching within 260 steps")

        named = False
        for _ in range(6000):
            st = g2.st()
            h = st.get("hatch")
            if h is not None:
                if h.get("naming") and not named:
                    ns = h.get("naming_state") or {}
                    if ns.get("ready"):
                        # Type 3 'A's then START -> A (OK)
                        for _ in range(3):
                            g2.tap("a", gap=8)
                        g2.tap("start", gap=8)
                        g2.tap("a", gap=8)
                        named = True
                    else:
                        g2.step(2)
                elif h["phase"] == 10 and not named:
                    # YES (cursor 0) -> opens NamingScreen
                    if h.get("choice", 0) != 0:
                        g2.tap("up", gap=2)
                    else:
                        g2.tap("a", gap=2)
                else:
                    g2.step(2)
            elif st.get("script") or st.get("locked"):
                g2.interact()
            elif st["mode"] == "overworld":
                break
            else:
                g2.step(2)
        require(named, "hatch naming screen must have been entered and confirmed")
        saved2 = _saved(g2)
        nick = saved2["party"][1]["nickname"]
        require(len(nick) >= 1 and nick != "TOGEPI",
                f"expected custom nickname committed on hatched TOGEPI, got {nick!r}")
    finally:
        _close(g2, w2, "dc10")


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
    print(f"\nDAYCARE {passed}/{total} PASS in {time.monotonic() - t0:.1f}s", flush=True)
    return passed, failed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", action="store_true", help="List all Daycare & Egg Hatching regression cases")
    ap.add_argument("--only", help="Comma-separated case IDs or short prefixes (e.g. dc01,dc07)")
    ap.add_argument("--artifacts", type=Path, help="Optional directory to capture evidence screenshots")
    args = ap.parse_args()

    if args.list:
        for cid, desc, _ in CASES:
            print(f"{cid:62s} {desc}")
        return 0

    ensure_binary()
    _, failed = run_selected(args.only, args.artifacts)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
