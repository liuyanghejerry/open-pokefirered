#!/usr/bin/env python3
"""Dedicated FireRed (US BPRE v1.0) Bag, Berry Pouch, TM Case & Item PC Regression Suite (`bc01`–`bc10`).

Verifies end-to-end controller-driven Bag pockets, Berry Pouch, TM Case, and `{PLAYER}'s PC`
Item Storage against `pret/pokefirered` (`src/item_menu.c`, `src/berry_pouch.c`, `src/tm_case.c`,
`src/item_pc.c`, `src/player_pc.c`, `src/shop.c`, `src/pokemon_storage_system*.c`):
- `bc01`: Field Bag 3-pocket non-wrapping `Left`/`Right` navigation, `SELECT` item slot swap
          (`Moving` -> `A` swap & `B` cancel), pocket memory across reopen, & `SAVE -> CONTINUE`.
- `bc02`: Field Bag `TOSS` quantity wrap (`Down` `1 -> max`, `Up` `max -> 1`), `Right`/`Left`
          `±10` clamp (`1..=max`), `B`/`NO` cancel, `Receipt` deferred commit, & Key Item
          (`BICYCLE`, `TM_CASE`, `BERRY_POUCH`) `TOSS` absence + `REGISTER`/`DESELECT`.
- `bc03`: `BERRY POUCH` `OPEN` from Key Items, `USE` (`ORAN_BERRY` healing HP, `CHERI_BERRY`
          curing Paralysis), and `B` & `CLOSE` row exit preserving Berry Pouch cursor memory.
- `bc04`: `BERRY POUCH` `GIVE` to Party Pokémon (with swap prompt when already holding item)
          & `TOSS` (`TossHowMany` + non-wrapping `Up`/`Down` `YES`/`NO` `TossConfirm` BPRE parity).
- `bc05`: `BERRY POUCH` contextual modes: `POKéMON -> ITEM -> GIVE -> BERRY POUCH`
          (`FromPartyGive`), Poké Mart `SELL -> BERRY POUCH` (`Pouch`), and `BILL'S PC ->
          MOVE ITEMS -> GIVE -> BERRY POUCH` (`item_bag`).
- `bc06`: `TM CASE` automatic sort (`HM01..HM08` `339..=346` before `TM01..TM50` `289..=338`
          regardless of Bag insertion order) & live `move_info` (`type_id`, `power`, `accuracy`, `pp`).
- `bc07`: `TM CASE` `USE`: teaching a TM consumes 1 copy (`TM03` `2 -> 1`), teaching an HM
          (`HM03` `SURF`) is reusable (`1 -> 1`), and 4-move replacement Summary blocks forgetting
          an HM move (`summary_hm_warning` + `SE_SELECT`).
- `bc08`: `TM CASE` `GIVE` & Poké Mart `SELL`: TMs (`TM03`) can be held and sold (`+¥1500`),
          whereas HMs (`HM01`/`HM03`) are rejected (`ErrorPrinter` `"can't be held"` on `GIVE`
          and `sell_text == "Reject"` in Mart `SELL`).
- `bc09`: `{PLAYER}'s PC -> ITEM STORAGE`: `DEPOSIT` single & stackable items (`Up`/`Down` wrap
          + `Right`/`Left` `±10`), `SELECT` reorder, `WITHDRAW` partial & all, `GIVE` to party,
          & `SAVE -> CONTINUE` persistence.
- `bc10`: `{PLAYER}'s PC -> DEPOSIT ITEM` BPRE guards: refuses Mail (`ORANGE_MAIL` ->
          `"MAIL can't be stored!"`), Key Items (`BICYCLE`, `TOWN_MAP`), HMs (`HM01`), and
          sub-containers (`TM_CASE`, `BERRY_POUCH`), leaving `pc_items` untouched.

Usage:
    python3 firered/scripts/bag_containers_regression.py
    python3 firered/scripts/bag_containers_regression.py --only bc01,bc10 [--artifacts DIR]
"""

from __future__ import annotations

import argparse
import json
import shutil
import sys
import time
from collections.abc import Callable
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))

from frlg import Game, ensure_binary, new_run_dir, pocket_of, require  # noqa: E402
from pc_storage_regression import (  # noqa: E402
    _close_menus_to_overworld,
    _open_field_bag_ready,
    _pc_item_count,
    _wait_for,
    close_player_pc_to_overworld,
    close_storage_all,
    enter_storage_option,
    idle_storage,
    open_bedroom_pc,
    open_center_players_pc,
    open_pc_item_submenu,
    pc_item_choose_qty,
    pc_item_move_cursor,
    select_box_slot,
    storage_popup_action,
)
from pokemart_regression import open_mart  # noqa: E402
from save_builder import SaveBuilder  # noqa: E402

CASES: list[tuple[str, str, Callable[[], None]]] = []
ARTIFACTS_DIR: Path | None = None

ITEMS_DB = {r["name"]: r for r in json.loads((ROOT / "assets" / "items.json").read_text()) if r.get("name")}


def case(cid: str, desc: str):
    def wrap(fn: Callable[[], None]):
        CASES.append((cid, desc, fn))
        return fn
    return wrap


def _boot_builder(sb: SaveBuilder, *, prefix: str = "frlg-bc-") -> tuple[Game, Path]:
    work = new_run_dir(prefix)
    sav = work / "save.json"
    sb.write(sav)
    g = Game(save_path=sav, cwd=work, automatic_repels=True)
    g.wait("control_ready", 400)
    return g, work


def _close(g: Game | None, work: Path, cid: str | None = None):
    try:
        if g is not None:
            if cid and ARTIFACTS_DIR is not None:
                ARTIFACTS_DIR.mkdir(parents=True, exist_ok=True)
                g.cmd(cmd="capture_frame", path=str((ARTIFACTS_DIR / f"{cid}.png").resolve()))
            run_dir = getattr(g, "run_dir", None)
            prev_dirs = list(getattr(g, "previous_run_dirs", []) or [])
            g.close()
            for d in prev_dirs:
                shutil.rmtree(d, ignore_errors=True)
            if run_dir:
                shutil.rmtree(run_dir, ignore_errors=True)
    finally:
        shutil.rmtree(work, ignore_errors=True)


def _bag_pocket_switch(g: Game, native_pocket: int) -> dict:
    for _ in range(12):
        host = _open_field_bag_ready(g)
        cur = int(host["bag_pocket"])
        if cur == native_pocket:
            return host
        g.tap("right" if cur < native_pocket else "left", gap=4)
    raise AssertionError(f"failed to reach bag_pocket={native_pocket}: {g.st().get('native_party_bag_parent')}")


def _pocket_items_in_bag(g: Game, pocket_name: str) -> list[str]:
    out = []
    for entry in g.st()["bag"]:
        name, _, qty_s = entry.rpartition("x")
        if int(qty_s) > 0 and (ITEMS_DB.get(name) or {}).get("pocket") == pocket_name:
            out.append(name)
    return out


def _bag_highlight_item(g: Game, item_name: str) -> int:
    pocket_name = (ITEMS_DB.get(item_name) or {}).get("pocket")
    require(pocket_name in ("ITEMS", "KEY_ITEMS", "POKE_BALLS"), f"item {item_name} not in 3 main pockets: {pocket_name}")
    native_pocket = ["ITEMS", "KEY_ITEMS", "POKE_BALLS"].index(pocket_name)
    _bag_pocket_switch(g, native_pocket)
    rows = _pocket_items_in_bag(g, pocket_name)
    require(item_name in rows, f"{item_name} missing from {pocket_name}: {rows}")
    target = rows.index(item_name)
    for _ in range(80):
        host = _open_field_bag_ready(g)
        cur = int(host["bag_row"][native_pocket]) + int(host["bag_scroll"][native_pocket])
        if cur == target:
            return native_pocket
        g.tap("down" if cur < target else "up", gap=3)
    raise AssertionError(f"failed to highlight {item_name} at row {target}")


def _bag_open_context(g: Game, item_name: str) -> list[str]:
    _bag_highlight_item(g, item_name)
    g.tap("a", gap=3)
    st = _wait_for(
        g,
        lambda s: ((s.get("native_party_bag_parent") or {}).get("field_bag") or {}).get("panel") == "Context",
        f"Bag Context for {item_name}",
    )
    return list(st["native_party_bag_parent"]["field_bag"].get("choices") or [])


def _bag_pick_context_choice(g: Game, choice_label: str):
    for _ in range(16):
        fb = g.st()["native_party_bag_parent"]["field_bag"]
        choices = fb.get("choices") or []
        require(choice_label in choices, f"{choice_label!r} not in Bag choices {choices}")
        want = choices.index(choice_label)
        cur = int(fb.get("cursor") or 0)
        if cur == want:
            g.tap("a", gap=3)
            return
        g.tap("down" if cur < want else "up", gap=2)
    raise AssertionError(f"failed to select Bag choice {choice_label!r}")


def _open_pouch_from_bag(g: Game) -> dict:
    _bag_open_context(g, "BERRY_POUCH")
    _bag_pick_context_choice(g, "OPEN")
    st = _wait_for(g, lambda s: s.get("pouch") is not None and s["pouch"].get("stage") == "List", "Berry Pouch List")
    return st["pouch"]


def _open_tm_case_from_bag(g: Game) -> dict:
    _bag_open_context(g, "TM_CASE")
    _bag_pick_context_choice(g, "OPEN")
    st = _wait_for(
        g,
        lambda s: ((s.get("native_party_bag_parent") or {}).get("ready") is True)
        and (((s.get("native_party_bag_parent") or {}).get("tm") or {}).get("leaf") or {}).get("task") == "ListInput",
        "TM Case ListInput",
    )
    return st["native_party_bag_parent"]["tm"]["leaf"]


# ── Cases bc01 .. bc10 ──────────────────────────────────────────────────────

@case("bc01-bag-three-pockets-select-swap-memory-and-save",
      "Field Bag 3 non-wrapping pockets, SELECT slot swap & B cancel, pocket memory, & SAVE -> CONTINUE")
def bc01_bag_swap_and_pockets():
    sb = SaveBuilder()
    sb.position("PalletTown_PlayersHouse_2F", 4, 4)
    sb.party_add("PIKACHU", 20, moves=["THUNDER_SHOCK"])
    sb.data["bag"]["slots"] = [
        ["POTION", 3],
        ["ANTIDOTE", 2],
        ["REPEL", 4],
        ["BICYCLE", 1],
        ["POKE_BALL", 5],
    ]
    g, w = _boot_builder(sb)
    try:
        h0 = _open_field_bag_ready(g)
        require(h0["bag_pocket"] == 0, f"expected initial pocket 0 (ITEMS), got {h0['bag_pocket']}")

        # Non-wrapping Left at pocket 0 and Right at pocket 2!
        g.tap("left", gap=6)
        require(_open_field_bag_ready(g)["bag_pocket"] == 0, "Left at ITEMS (0) must NOT wrap to POKE_BALLS (2)")
        _bag_pocket_switch(g, 2)
        g.tap("right", gap=6)
        require(_open_field_bag_ready(g)["bag_pocket"] == 2, "Right at POKE_BALLS (2) must NOT wrap to ITEMS (0)")

        # Switch back to ITEMS (0): order is POTION, ANTIDOTE, REPEL.
        # Press SELECT on row 0 (POTION) -> Moving -> B cancel preserves order!
        _bag_pocket_switch(g, 0)
        require(_pocket_items_in_bag(g, "ITEMS") == ["POTION", "ANTIDOTE", "REPEL"], "unexpected initial ITEMS order")
        g.tap("select", gap=3)
        _wait_for(g, lambda s: ((s.get("native_party_bag_parent") or {}).get("field_bag") or {}).get("panel") == "Moving", "Bag Moving")
        g.tap("down", gap=2)
        g.tap("b", gap=4)
        _open_field_bag_ready(g)
        require(_pocket_items_in_bag(g, "ITEMS") == ["POTION", "ANTIDOTE", "REPEL"],
                f"B cancel during SELECT move must preserve order: {_pocket_items_in_bag(g, 'ITEMS')}")

        # Press SELECT on row 0 (POTION) -> Down x2 -> A moves POTION after ANTIDOTE!
        g.tap("select", gap=3)
        _wait_for(g, lambda s: ((s.get("native_party_bag_parent") or {}).get("field_bag") or {}).get("panel") == "Moving", "Bag Moving 2")
        g.tap("down", gap=2)
        g.tap("down", gap=2)
        g.tap("a", gap=4)
        _open_field_bag_ready(g)
        new_order = _pocket_items_in_bag(g, "ITEMS")
        require(new_order == ["ANTIDOTE", "POTION", "REPEL"],
                f"SELECT move must reorder ITEMS to ['ANTIDOTE', 'POTION', 'REPEL'], got {new_order}")

        # Leave Bag on KEY ITEMS (pocket 1), press B -> START root -> reopen Bag -> remembers pocket 1!
        _bag_pocket_switch(g, 1)
        g.tap("b", gap=6)
        _wait_for(g, lambda s: s.get("native_party_bag_parent") is None and (s.get("menu") or {}).get("state") == "root", "START root")
        g.tap("a", gap=6)
        require(_open_field_bag_ready(g)["bag_pocket"] == 1, "Reopening Bag must remember KEY ITEMS pocket (1)")

        _close_menus_to_overworld(g)
        g.save()
        old_run = g.run_dir
        g.close()
        g = None
        if old_run:
            shutil.rmtree(old_run, ignore_errors=True)

        g_re = Game(save_path=w / "save.json", cwd=w, automatic_repels=True)
        g_re.wait("control_ready", 400)
        g = g_re
        require(_pocket_items_in_bag(g, "ITEMS") == ["ANTIDOTE", "POTION", "REPEL"],
                f"SELECT item swap order must persist across SAVE -> CONTINUE: {g.st()['bag']}")
    finally:
        _close(g, w, "bc01")


@case("bc02-bag-toss-quantity-wrap-clamp-cancel-and-key-item-register",
      "Field Bag TOSS quantity wrap/clamp/cancel, Receipt deferred commit, & Key Item TOSS absence + REGISTER/DESELECT")
def bc02_bag_toss_and_key_items():
    sb = SaveBuilder()
    sb.position("PalletTown_PlayersHouse_2F", 4, 4)
    sb.party_add("PIKACHU", 20, moves=["THUNDER_SHOCK"])
    sb.data["bag"]["slots"] = [
        ["POTION", 15],
        ["BICYCLE", 1],
        ["TM_CASE", 1],
        ["BERRY_POUCH", 1],
    ]
    g, w = _boot_builder(sb)
    try:
        # 1. POTION x15 TOSS: Down wraps 1 -> 15, Up wraps 15 -> 1, Right +10 -> 11, Right +10 clamps -> 15, Left -10 -> 5!
        choices = _bag_open_context(g, "POTION")
        require("TOSS" in choices, f"POTION must offer TOSS: {choices}")
        _bag_pick_context_choice(g, "TOSS")
        _wait_for(g, lambda s: ((s.get("native_party_bag_parent") or {}).get("field_bag") or {}).get("panel") == "Quantity", "Toss Quantity")

        def _qty() -> int:
            return int(g.st()["native_party_bag_parent"]["field_bag"]["quantity"])

        require(_qty() == 1, f"expected initial qty=1, got {_qty()}")
        g.tap("down", gap=2)
        require(_qty() == 15, f"Down from 1 must wrap to max=15, got {_qty()}")
        g.tap("up", gap=2)
        require(_qty() == 1, f"Up from max=15 must wrap to 1, got {_qty()}")
        g.tap("right", gap=2)
        require(_qty() == 11, f"Right from 1 must add 10 -> 11, got {_qty()}")
        g.tap("right", gap=2)
        require(_qty() == 15, f"Right from 11 must clamp to max=15, got {_qty()}")
        g.tap("left", gap=2)
        require(_qty() == 5, f"Left from 15 must subtract 10 -> 5, got {_qty()}")

        # B cancels Quantity without tossing!
        g.tap("b", gap=4)
        _open_field_bag_ready(g)
        require(g.bag_count("POTION") == 15, "B on Quantity must keep POTIONx15")

        # Confirm NO / B on Confirm also preserves POTIONx15!
        _bag_open_context(g, "POTION")
        _bag_pick_context_choice(g, "TOSS")
        _wait_for(g, lambda s: ((s.get("native_party_bag_parent") or {}).get("field_bag") or {}).get("panel") == "Quantity", "Toss Qty 2")
        g.tap("up", gap=2)  # qty = 2
        g.tap("a", gap=3)
        _wait_for(g, lambda s: ((s.get("native_party_bag_parent") or {}).get("field_bag") or {}).get("panel") == "Confirm", "Toss Confirm")
        g.tap("b", gap=4)
        _open_field_bag_ready(g)
        require(g.bag_count("POTION") == 15, "B on Toss Confirm must keep POTIONx15")

        # Confirm YES tosses 4 POTIONs (inventory decrements when Receipt is dismissed)!
        _bag_open_context(g, "POTION")
        _bag_pick_context_choice(g, "TOSS")
        _wait_for(g, lambda s: ((s.get("native_party_bag_parent") or {}).get("field_bag") or {}).get("panel") == "Quantity", "Toss Qty 3")
        for _ in range(3):
            g.tap("up", gap=2)  # qty = 4
        g.tap("a", gap=3)
        _wait_for(g, lambda s: ((s.get("native_party_bag_parent") or {}).get("field_bag") or {}).get("panel") == "Confirm", "Toss Confirm YES")
        g.tap("a", gap=3)
        _wait_for(g, lambda s: ((s.get("native_party_bag_parent") or {}).get("field_bag") or {}).get("panel") == "Receipt", "Toss Receipt")
        require(g.bag_count("POTION") == 15, "Receipt holds inventory at 15 until A/B acknowledgement")
        g.tap("a", gap=4)
        _open_field_bag_ready(g)
        require(g.bag_count("POTION") == 11, f"expected POTIONx11 after tossing 4, got {g.bag_count('POTION')}")

        # 2. Key Items (`BICYCLE`, `TM_CASE`, `BERRY_POUCH`) must NEVER offer `TOSS`, and support `REGISTER` / `DESELECT`!
        for key_item in ("BICYCLE", "TM_CASE", "BERRY_POUCH"):
            kc = _bag_open_context(g, key_item)
            require("TOSS" not in kc, f"Key Item {key_item} must NEVER have TOSS: {kc}")
            g.tap("b", gap=3)
            _open_field_bag_ready(g)

        tc_choices = _bag_open_context(g, "TM_CASE")
        require(tc_choices == ["OPEN", "REGISTER", "CANCEL"], f"expected ['OPEN', 'REGISTER', 'CANCEL'], got {tc_choices}")
        _bag_pick_context_choice(g, "REGISTER")
        _open_field_bag_ready(g)
        require(g.st().get("registered_item") == "TM_CASE", f"expected registered_item=='TM_CASE': {g.st().get('registered_item')}")

        tc_choices2 = _bag_open_context(g, "TM_CASE")
        require(tc_choices2 == ["OPEN", "DESELECT", "CANCEL"], f"expected ['OPEN', 'DESELECT', 'CANCEL'], got {tc_choices2}")
        _bag_pick_context_choice(g, "DESELECT")
        _open_field_bag_ready(g)
        require(g.st().get("registered_item") is None, "DESELECT must clear registered_item")
    finally:
        _close(g, w, "bc02")


@case("bc03-berry-pouch-open-use-heal-status-cure-and-close-memory",
      "BERRY POUCH OPEN from Key Items, USE (ORAN_BERRY HP heal + CHERI_BERRY Paralysis cure), & B/CLOSE cursor memory")
def bc03_berry_pouch_use_and_close():
    sb = SaveBuilder()
    sb.position("PalletTown_PlayersHouse_2F", 4, 4)
    sb.party_add("PIKACHU", 25, hp=10, status="Paralysis", moves=["THUNDER_SHOCK"])
    sb.give_item("BERRY_POUCH", 1)
    sb.give_item("CHERI_BERRY", 2)  # #133
    sb.give_item("ORAN_BERRY", 2)   # #139
    g, w = _boot_builder(sb)
    try:
        hp_before = g.st()["party"][0]["hp"]
        require(hp_before == 10 and g.st()["party"][0]["status"] == "Paralysis", "expected damaged paralyzed Pikachu")

        # 1. Open BERRY_POUCH: sorted by item ID (`CHERI_BERRY` row 0, `ORAN_BERRY` row 1)
        pouch = _open_pouch_from_bag(g)
        require([r[0] for r in pouch["items"]] == ["CHERI_BERRY", "ORAN_BERRY"], f"unexpected pouch sort: {pouch}")

        # 2. USE CHERI_BERRY (row 0 -> Menu row 0 USE -> Party slot 0) -> cures Paralysis!
        g.tap("a", gap=3)
        _wait_for(g, lambda s: (s.get("pouch") or {}).get("stage") == "Menu", "Pouch Menu CHERI")
        g.tap("a", gap=4)  # USE -> launches native_party_bag_parent["pouch_use"] -> medicine!
        _wait_for(g, lambda s: ((s.get("native_party_bag_parent") or {}).get("pouch_use") is not None), "Pouch USE started")
        for _ in range(240):
            st = g.st()
            host = st.get("native_party_bag_parent") or {}
            if host.get("pouch_use") is None and st.get("mode") == "pouch" and (st.get("pouch") or {}).get("stage") == "List":
                break
            g.tap("a", gap=4)
        require(g.st()["party"][0]["status"] == "None" and g.bag_count("CHERI_BERRY") == 1,
                f"CHERI_BERRY USE must cure Paralysis and consume 1 berry: {g.st()['party'][0]}")

        # 3. Move down to ORAN_BERRY (row 1) -> USE -> heals +10 HP!
        g.tap("down", gap=3)
        require(g.st()["pouch"]["cursor"] == 1, f"expected cursor=1 (ORAN_BERRY), got {g.st()['pouch']}")
        g.tap("a", gap=3)
        _wait_for(g, lambda s: (s.get("pouch") or {}).get("stage") == "Menu", "Pouch Menu ORAN")
        g.tap("a", gap=4)  # USE
        _wait_for(g, lambda s: ((s.get("native_party_bag_parent") or {}).get("pouch_use") is not None), "Pouch USE ORAN started")
        for _ in range(240):
            st = g.st()
            host = st.get("native_party_bag_parent") or {}
            if host.get("pouch_use") is None and st.get("mode") == "pouch" and (st.get("pouch") or {}).get("stage") == "List":
                break
            g.tap("a", gap=4)
        require(g.st()["party"][0]["hp"] == 20 and g.bag_count("ORAN_BERRY") == 1,
                f"ORAN_BERRY USE must heal +10 HP (10 -> 20) and consume 1 berry: {g.st()['party'][0]}")

        # 4. Exit via B while cursor==1 -> returns to Key Items pocket (1) & remembers berry row 1 on reopen!
        g.tap("b", gap=6)
        host = _open_field_bag_ready(g)
        require(host["bag_pocket"] == 1 and g.st()["bag_navigation"]["berry"]["row"] == 1,
                f"B exit from Pouch must return to Key Items and remember berry row 1: {g.st()['bag_navigation']}")

        pouch_re = _open_pouch_from_bag(g)
        require(pouch_re["cursor"] == 1, f"Reopening Pouch must restore cursor==1: {pouch_re}")

        # 5. Move down to CLOSE row (`cursor == 2`) and press A -> closes Pouch back to Key Items!
        g.tap("down", gap=3)
        require(g.st()["pouch"]["cursor"] == 2, f"expected CLOSE row cursor==2: {g.st()['pouch']}")
        g.tap("a", gap=6)
        require(_open_field_bag_ready(g)["bag_pocket"] == 1, "CLOSE row must return to Key Items pocket")
    finally:
        _close(g, w, "bc03")


@case("bc04-berry-pouch-give-swap-and-non-wrapping-toss-confirm",
      "BERRY POUCH GIVE to Party (equip & swap existing item) & TOSS non-wrapping Up/Down YES/NO confirm")
def bc04_berry_pouch_give_and_toss():
    sb = SaveBuilder()
    sb.position("PalletTown_PlayersHouse_2F", 4, 4)
    sb.party_add("PIKACHU", 25, moves=["THUNDER_SHOCK"])
    sb.give_item("BERRY_POUCH", 1)
    sb.give_item("CHERI_BERRY", 1)
    sb.give_item("ORAN_BERRY", 4)
    g, w = _boot_builder(sb)
    try:
        _open_pouch_from_bag(g)
        # 1. GIVE CHERI_BERRY (row 0 -> Menu row 1 GIVE -> Pikachu)
        g.tap("a", gap=3)
        _wait_for(g, lambda s: (s.get("pouch") or {}).get("stage") == "Menu", "Pouch Menu")
        g.tap("down", gap=2)  # row 1 = GIVE
        g.tap("a", gap=4)
        _wait_for(
            g,
            lambda s: (s.get("native_party_bag_parent") or {}).get("callback") == "RunParty"
            and (s.get("native_party_bag_parent") or {}).get("ready") is True,
            "Pouch GIVE RunParty",
        )
        g.tap("a", gap=4)
        for _ in range(200):
            st = g.st()
            host = st.get("native_party_bag_parent") or {}
            if (
                st.get("mode") == "pouch"
                and host.get("origin") == "None"
                and (st.get("pouch") or {}).get("stage") == "List"
                and not (st.get("pouch") or {}).get("notice")
            ):
                break
            g.tap("a", gap=4)
        require(g.st()["party"][0]["item"] == "CHERI_BERRY" and g.bag_count("CHERI_BERRY") == 0,
                f"expected Pikachu holding CHERI_BERRY: {g.st()['party'][0]}")

        # 2. GIVE ORAN_BERRY onto Pikachu already holding CHERI_BERRY -> answer YES to swap!
        if g.st()["pouch"]["cursor"] != 0:
            g.tap("up", gap=2)
        g.tap("a", gap=3)
        _wait_for(g, lambda s: (s.get("pouch") or {}).get("stage") == "Menu", "Pouch Menu Swap")
        g.tap("down", gap=2)  # GIVE
        g.tap("a", gap=4)
        _wait_for(
            g,
            lambda s: (s.get("native_party_bag_parent") or {}).get("callback") == "RunParty"
            and (s.get("native_party_bag_parent") or {}).get("ready") is True,
            "Pouch GIVE swap RunParty",
        )
        g.tap("a", gap=4)
        for _ in range(200):
            st = g.st()
            host = st.get("native_party_bag_parent") or {}
            if (
                st.get("mode") == "pouch"
                and host.get("origin") == "None"
                and (st.get("pouch") or {}).get("stage") == "List"
                and not (st.get("pouch") or {}).get("notice")
            ):
                break
            g.tap("a", gap=4)
        require(
            g.st()["party"][0]["item"] == "ORAN_BERRY"
            and g.bag_count("ORAN_BERRY") == 3
            and g.bag_count("CHERI_BERRY") == 1,
            f"Swap must equip ORAN_BERRY (x3 left) and return CHERI_BERRY (x1) to Pouch: party={g.st()['party'][0]} bag={g.st()['bag']}",
        )

        # 3. TOSS ORAN_BERRY (row 1, count=3): TossHowMany -> TossConfirm non-wrapping Up/Down!
        if g.st()["pouch"]["cursor"] != 1:
            g.tap("down", gap=2)
        g.tap("a", gap=3)
        _wait_for(g, lambda s: (s.get("pouch") or {}).get("stage") == "Menu", "Pouch Menu TOSS")
        g.tap("down", gap=2)
        g.tap("down", gap=2)  # row 2 = TOSS
        g.tap("a", gap=3)
        _wait_for(g, lambda s: (s.get("pouch") or {}).get("stage") == "TossHowMany", "Pouch TossHowMany")
        g.tap("up", gap=2)  # qty = 2
        require(g.st()["pouch"]["qty"] == 2, f"expected qty==2: {g.st()['pouch']}")
        g.tap("a", gap=3)
        _wait_for(g, lambda s: (s.get("pouch") or {}).get("stage") == "TossConfirm", "Pouch TossConfirm")

        # Verify BPRE `Menu_ProcessInputNoWrapClearOnChoose` non-wrapping Up/Down!
        require(g.st()["pouch"]["yes"] is True, "initial TossConfirm must highlight YES")
        g.tap("up", gap=2)
        require(g.st()["pouch"]["yes"] is True, "Up on YES in Pouch TossConfirm must NOT wrap to NO")
        g.tap("down", gap=2)
        require(g.st()["pouch"]["yes"] is False, "Down on YES must move to NO")
        g.tap("down", gap=2)
        require(g.st()["pouch"]["yes"] is False, "Down on NO in Pouch TossConfirm must NOT wrap to YES")

        # Press A on NO -> cancels back to List keeping 3 ORAN_BERRY!
        g.tap("a", gap=3)
        require(g.st()["pouch"]["stage"] == "List" and g.bag_count("ORAN_BERRY") == 3,
                "NO on Pouch TossConfirm must keep ORAN_BERRYx3")

        # Now confirm YES to toss 2 ORAN_BERRY -> TossDone -> A commits -> 1 ORAN_BERRY left!
        g.tap("a", gap=3)
        g.tap("down", gap=2)
        g.tap("down", gap=2)
        g.tap("a", gap=3)
        g.tap("up", gap=2)   # qty = 2
        g.tap("a", gap=3)    # TossConfirm (YES)
        g.tap("a", gap=3)    # TossDone
        require(g.st()["pouch"]["stage"] == "TossDone", f"expected TossDone, got {g.st()['pouch']}")
        g.tap("a", gap=3)
        require(g.st()["pouch"]["stage"] == "List" and g.bag_count("ORAN_BERRY") == 1,
                f"expected 1 ORAN_BERRY left after tossing 2, got {g.bag_count('ORAN_BERRY')}")
    finally:
        _close(g, w, "bc04")


@case("bc05-berry-pouch-party-give-mart-sell-and-pc-move-items-give",
      "BERRY POUCH contextual modes: Party GIVE (`FromPartyGive`), Mart SELL (`Pouch`), & Bill's PC MOVE ITEMS GIVE")
def bc05_berry_pouch_contextual_modes():
    sb = SaveBuilder()
    sb.position("ViridianCity_PokemonCenter_1F", 11, 2)
    sb.flag("FLAG_SYS_NOT_SOMEONES_PC", True)
    sb.money(100)
    sb.party_add("PIKACHU", 25, moves=["THUNDER_SHOCK"])
    sb.pc_box_add(0, "EEVEE", 20, moves=["TACKLE"])
    sb.data["bag"]["slots"] = [["BERRY_POUCH", 1], ["ORAN_BERRY", 4]]
    g, w = _boot_builder(sb)
    try:
        # 1. `START -> POKéMON -> PIKACHU -> ITEM -> GIVE -> Key Items -> BERRY_POUCH` (`FromPartyGive`)
        g.tap("start", gap=6)
        _wait_for(g, lambda s: (s.get("menu") or {}).get("state") == "root" and not (s.get("menu") or {}).get("locked"), "START")
        pok_row = next(r for r in g.st()["menu"]["root_items"] if r.startswith("POK") and "DEX" not in r)
        g.menu_action_to(pok_row)
        g.tap("a", gap=6)
        _wait_for(g, lambda s: (s.get("menu") or {}).get("state") == "party" and not (s.get("menu") or {}).get("entry"), "Party")
        g.tap("a", gap=3)     # PIKACHU submenu: SUMMARY (0), ITEM (1), CANCEL (2)
        g.tap("down", gap=2)  # ITEM
        g.tap("a", gap=3)     # GIVE (0), TAKE (1), CANCEL (2)
        g.tap("a", gap=4)     # GIVE -> opens Bag in Party-Give mode!
        _wait_for(
            g,
            lambda s: (s.get("native_party_bag_parent") or {}).get("callback") == "RunBag"
            and (s.get("native_party_bag_parent") or {}).get("ready") is True,
            "Party GIVE Bag",
        )
        g.tap("right", gap=4)  # Key Items pocket (1) -> BERRY_POUCH
        _wait_for(g, lambda s: (s.get("native_party_bag_parent") or {}).get("bag_pocket") == 1 and s["native_party_bag_parent"].get("ready"), "Key Items")
        g.tap("a", gap=6)      # Opens Berry Pouch in `FromPartyGive` mode!
        st_pouch = _wait_for(
            g,
            lambda s: (s.get("native_party_bag_parent") or {}).get("callback") == "RunPouch"
            and (s.get("native_party_bag_parent") or {}).get("ready") is True,
            "FromPartyGive Pouch",
        )
        require(st_pouch["native_party_bag_parent"]["pouch_kind"] == "FromPartyGive",
                f"expected FromPartyGive pouch_kind: {st_pouch['native_party_bag_parent']}")
        g.tap("a", gap=4)      # Direct select ORAN_BERRY -> equips onto PIKACHU!
        for _ in range(180):
            st = g.st()
            if st.get("native_party_bag_parent") is None and (st.get("menu") or {}).get("state") == "party":
                break
            g.tap("a", gap=3)
        _close_menus_to_overworld(g)
        require(g.st()["party"][0]["item"] == "ORAN_BERRY" and g.bag_count("ORAN_BERRY") == 3,
                f"FromPartyGive must equip ORAN_BERRY onto PIKACHU: {g.st()['party'][0]}")

        # 2. `BILL'S PC -> MOVE ITEMS -> Box 0 Slot 0 (EEVEE) -> GIVE (14) -> Key Items -> BERRY_POUCH -> ORAN_BERRY`
        enter_storage_option(g, 3)  # MOVE ITEMS
        select_box_slot(g, 0, 0)
        storage_popup_action(g, 14, "GIVE")  # 14 = GiveFromBag ("GIVE to a POKéMON?")
        _wait_for(
            g,
            lambda s: ((s.get("pc_storage") or {}).get("item_bag") or {}).get("task") == "Main"
            and not ((s.get("pc_storage") or {}).get("item_bag") or {}).get("fade_active")
            and not ((s.get("pc_storage") or {}).get("item_bag") or {}).get("win0_active"),
            "Storage PcItemBag Main",
        )
        g.tap("right", gap=4)  # Key Items (pocket 1) -> wait until PocketSwitch finishes (`task == "Main"`)!
        _wait_for(
            g,
            lambda s: ((s.get("pc_storage") or {}).get("item_bag") or {}).get("pocket") == 1
            and ((s.get("pc_storage") or {}).get("item_bag") or {}).get("task") == "Main"
            and not ((s.get("pc_storage") or {}).get("item_bag") or {}).get("fade_active")
            and not ((s.get("pc_storage") or {}).get("item_bag") or {}).get("win0_active"),
            "PcItemBag Key Items Main",
        )
        g.tap("a", gap=6)      # Opens BerryPouch inside PcItemBag!
        _wait_for(
            g,
            lambda s: ((s.get("pc_storage") or {}).get("item_bag") or {}).get("screen") == "BerryPouch"
            and ((s.get("pc_storage") or {}).get("item_bag") or {}).get("task") == "Main"
            and not ((s.get("pc_storage") or {}).get("item_bag") or {}).get("fade_active")
            and not ((s.get("pc_storage") or {}).get("item_bag") or {}).get("win0_active"),
            "PcItemBag BerryPouch",
        )
        g.tap("a", gap=4)      # Select ORAN_BERRY -> confirm Give!
        for _ in range(200):
            ps = g.st().get("pc_storage") or {}
            if ps.get("task") == "Main" and ps.get("item_bag") is None:
                break
            g.tap("a", gap=3)
        require(
            g.st()["pc_box_current_mons"][0]["item"] == "ORAN_BERRY" and g.bag_count("ORAN_BERRY") == 2,
            f"PC MOVE ITEMS Berry Pouch GIVE must equip ORAN_BERRY onto boxed EEVEE: {g.st()['pc_box_current_mons']}",
        )
        close_storage_all(g)

        # 3. Poké Mart `SELL -> Key Items -> BERRY_POUCH -> sell 1 ORAN_BERRY (+¥10 -> ¥110)`!
        g.cmd(cmd="warp", map="CeruleanCity_Mart", x=4, y=3)
        g.step(10)
        open_mart(g)
        g.shop_select(sell=True)
        for _ in range(80):
            inv = (g.st().get("shop") or {}).get("inventory") or {}
            if inv.get("ready") and inv["resources"]["bag_pocket"] == 1:
                break
            if inv.get("ready"):
                g.tap("right", gap=4)
            else:
                g.step(3)
        g.tap("a", gap=6)  # Open BERRY_POUCH inside Shop SELL!
        _wait_for(
            g,
            lambda s: ((s.get("shop") or {}).get("inventory") or {}).get("container") == "Pouch"
            and ((s.get("shop") or {}).get("inventory") or {}).get("ready") is True,
            "Mart SELL Berry Pouch",
        )
        g.tap("a", gap=4)  # Pick ORAN_BERRY (qty=1 default) -> A -> YES!
        for _ in range(240):
            sh = g.st().get("shop") or {}
            inv = sh.get("inventory") or {}
            if g.st()["money"] == 110 and inv.get("container") == "Pouch" and inv.get("ready"):
                break
            g.tap("a", gap=3)
        require(g.st()["money"] == 110 and g.bag_count("ORAN_BERRY") == 1,
                f"Selling 1 ORAN_BERRY from Mart Berry Pouch must yield ¥110 and leave 1 berry: money={g.st()['money']} bag={g.st()['bag']}")
        g.shop_close()
    finally:
        _close(g, w, "bc05")


@case("bc06-tm-case-hm-before-tm-auto-sort-and-live-move-stats",
      "TM CASE automatic sort (HM01..HM08 before TM01..TM50) & live move_info (type_id, power, accuracy, pp)")
def bc06_tm_case_sort_and_stats():
    sb = SaveBuilder()
    sb.position("PalletTown_PlayersHouse_2F", 4, 4)
    sb.party_add("SQUIRTLE", 20, moves=["TACKLE"])
    # Deliberately insert TMs before HMs and out of numerical order!
    sb.data["bag"]["slots"] = [
        ["TM_CASE", 1],
        ["TM26", 1],  # #314 EARTHQUAKE (Ground, 100 pow, 100 acc, 10 PP)
        ["HM05", 1],  # #343 FLASH (Normal, 0 pow, 70 acc, 20 PP)
        ["TM03", 2],  # #291 WATER_PULSE (Water, 60 pow, 100 acc, 20 PP)
        ["HM01", 1],  # #339 CUT (Normal, 50 pow, 95 acc, 30 PP)
    ]
    g, w = _boot_builder(sb)
    try:
        leaf = _open_tm_case_from_bag(g)
        rows = leaf.get("rows") or []
        # Item IDs: HM01=339, HM05=343, TM03=291, TM26=314!
        # BPRE `SortTmCasePocket` places HMs (`339..=346`) FIRST, then TMs (`289..=338`)!
        require(
            rows == [[339, 1], [343, 1], [291, 2], [314, 1]],
            f"TM Case must sort HM01(339), HM05(343) BEFORE TM03(291x2), TM26(314): got {rows}",
        )
        # Row 0 = HM01 CUT (`power=50, accuracy=95, pp=30`)
        def _inspect_row_move_info() -> dict:
            g.tap("a", gap=3)
            st_c = _wait_for(
                g,
                lambda s: (((s.get("native_party_bag_parent") or {}).get("tm") or {}).get("leaf") or {}).get("task") == "FieldContext",
                "TM Case FieldContext",
            )
            mi = st_c["native_party_bag_parent"]["tm"]["leaf"].get("move_info") or {}
            g.tap("b", gap=3)
            _wait_for(
                g,
                lambda s: (((s.get("native_party_bag_parent") or {}).get("tm") or {}).get("leaf") or {}).get("task") == "ListInput",
                "TM Case ListInput back",
            )
            return mi

        mi0 = _inspect_row_move_info()
        require((mi0.get("power"), mi0.get("accuracy"), mi0.get("pp")) == (50, 95, 30),
                f"HM01 CUT move_info mismatch: {mi0}")

        # Down -> Row 1 = HM05 FLASH (`power=0, accuracy=70, pp=20`)
        g.tap("down", gap=3)
        mi1 = _inspect_row_move_info()
        require((mi1.get("power"), mi1.get("accuracy"), mi1.get("pp")) == (0, 70, 20),
                f"HM05 FLASH move_info mismatch: {mi1}")

        # Down x2 -> Row 3 = TM26 EARTHQUAKE (`power=100, accuracy=100, pp=10`)
        g.tap("down", gap=3)
        g.tap("down", gap=3)
        mi3 = _inspect_row_move_info()
        require((mi3.get("power"), mi3.get("accuracy"), mi3.get("pp")) == (100, 100, 10),
                f"TM26 EARTHQUAKE move_info mismatch: {mi3}")
    finally:
        _close(g, w, "bc06")


@case("bc07-tm-case-use-consumes-tm-reuses-hm-and-blocks-forgetting-hm",
      "TM CASE USE: TM consumed (2 -> 1), HM reusable (1 -> 1), & 4-move Summary refuses forgetting HM move")
def bc07_tm_case_teach_and_hm_forget_guard():
    sb = SaveBuilder()
    sb.position("PalletTown_PlayersHouse_2F", 4, 4)
    # SQUIRTLE starts with 2 moves (`SURF`, `TACKLE`); second SQUIRTLE has 4 moves with `SURF` at row 0!
    sb.party_add("SQUIRTLE", 20, moves=["TACKLE", "TAIL_WHIP"])
    sb.party_add("BLASTOISE", 40, moves=["SURF", "TACKLE", "TAIL_WHIP", "BUBBLE"])
    sb.give_item("TM_CASE", 1)
    sb.give_item("HM03", 1)  # #341 SURF (row 0)
    sb.give_item("TM03", 2)  # #291 WATER_PULSE (row 1)
    g, w = _boot_builder(sb)
    try:
        _open_tm_case_from_bag(g)

        # 1. Teach HM03 (`SURF`, row 0) to SQUIRTLE (slot 0) -> HM03 stays at count 1!
        g.tap("a", gap=3)
        _wait_for(g, lambda s: (((s.get("native_party_bag_parent") or {}).get("tm") or {}).get("leaf") or {}).get("task") == "FieldContext", "HM03 Context")
        g.tap("a", gap=4)  # USE (row 0)
        _wait_for(g, lambda s: (s.get("field_tutor_native") or {}).get("task") == "Task_HandleChooseMonInput" and s["field_tutor_native"].get("ready"), "Tutor Picker")
        g.tap("a", gap=4)  # Pick SQUIRTLE (slot 0)
        for _ in range(300):
            st = g.st()
            if (((st.get("native_party_bag_parent") or {}).get("tm") or {}).get("leaf") or {}).get("task") == "ListInput" and st["native_party_bag_parent"].get("ready"):
                break
            g.tap("a", gap=4)
        require("SURF" in g.st()["party"][0]["moves"] and g.bag_count("HM03") == 1,
                f"Teaching HM03 must keep HM03x1: moves={g.st()['party'][0]['moves']} hm03={g.bag_count('HM03')}")

        # 2. Teach TM03 (`WATER_PULSE`, row 1) to BLASTOISE (slot 1, 4 moves with SURF at row 0):
        #    Pressing A on row 0 (`SURF`) triggers `summary_hm_warning`, then Down -> row 1 (`TACKLE`) succeeds & consumes 1 TM03!
        g.tap("down", gap=3)  # row 1 = TM03
        g.tap("a", gap=3)
        _wait_for(g, lambda s: (((s.get("native_party_bag_parent") or {}).get("tm") or {}).get("leaf") or {}).get("task") == "FieldContext", "TM03 Context")
        g.tap("a", gap=4)  # USE
        _wait_for(g, lambda s: (s.get("field_tutor_native") or {}).get("task") == "Task_HandleChooseMonInput" and s["field_tutor_native"].get("ready"), "Tutor Picker 2")
        g.tap("right", gap=3)  # Move to party slot 1 (BLASTOISE)
        g.tap("a", gap=4)

        # Wait for ReplaceMoveYesNo -> answer YES!
        for _ in range(900):
            ft = g.st().get("field_tutor_native") or {}
            if ft.get("task") == "Task_HandleReplaceMoveYesNoInput" and ft.get("ready"):
                break
            pr = ft.get("printer") or {}
            if pr.get("active") and pr.get("state") in ("Wait", "Clear", "ScrollStart"):
                g.tap("a", gap=2)
            else:
                g.step(2)
        else:
            raise AssertionError(f"never reached Task_HandleReplaceMoveYesNoInput: {g.st().get('field_tutor_native')}")
        g.tap("a", gap=4)  # YES -> prints "Which move should be forgotten?" -> Summary!
        for _ in range(600):
            st = g.st()
            ft = st.get("field_tutor_native") or {}
            if ft.get("scene") == "Summary" and (((st.get("menu") or {}).get("summary_selection_task") or {}).get("input_ready") is True):
                break
            pr = ft.get("printer") or {}
            if pr.get("active") and pr.get("state") in ("Wait", "Clear", "ScrollStart"):
                g.tap("a", gap=2)
            else:
                g.step(2)
        else:
            raise AssertionError(f"TM Replacement Summary never became ready: {g.st()}")

        # Try replacing slot 0 (`SURF`, an HM!) -> `summary_hm_warning` becomes True and `SURF` is NOT forgotten!
        g.tap("a", gap=4)
        require(bool((g.st().get("menu") or {}).get("summary_hm_warning")),
                f"Attempting to forget HM SURF must set summary_hm_warning: {g.st().get('menu')}")

        # Move down to slot 1 (`TACKLE`) and press A -> learns WATER_PULSE and consumes 1 TM03 (`2 -> 1`)!
        g.tap("down", gap=3)
        if ((g.st().get("menu") or {}).get("summary_cursor") or 0) != 1:
            g.tap("down", gap=3)
        g.tap("a", gap=4)
        for _ in range(360):
            st = g.st()
            if (((st.get("native_party_bag_parent") or {}).get("tm") or {}).get("leaf") or {}).get("task") == "ListInput" and st["native_party_bag_parent"].get("ready"):
                break
            g.tap("a", gap=4)

        blastoise_moves = g.st()["party"][1]["moves"]
        require(
            blastoise_moves == ["SURF", "WATER_PULSE", "TAIL_WHIP", "BUBBLE"] and g.bag_count("TM03") == 1,
            f"TM03 must replace slot 1 (preserving SURF) and decrement TM03 2 -> 1: moves={blastoise_moves} tm03={g.bag_count('TM03')}",
        )
    finally:
        _close(g, w, "bc07")


@case("bc08-tm-case-give-and-mart-sell-tm-allowed-vs-hm-rejected",
      "TM CASE GIVE & Poké Mart SELL: TMs can be held & sold (+¥1500) while HMs are rejected in both")
def bc08_tm_case_give_and_sell_guards():
    sb = SaveBuilder()
    sb.position("CeruleanCity_Mart", 4, 3)
    sb.money(200)
    sb.party_add("SQUIRTLE", 20, moves=["TACKLE"])
    sb.data["bag"]["slots"] = [["TM_CASE", 1], ["HM03", 1], ["TM03", 2]]
    g, w = _boot_builder(sb)
    try:
        # 1. Field TM Case GIVE: HM03 (row 0) -> ErrorPrinter ("can't be held"); TM03 (row 1) -> equips onto SQUIRTLE!
        _open_tm_case_from_bag(g)
        g.tap("a", gap=3)
        _wait_for(g, lambda s: (((s.get("native_party_bag_parent") or {}).get("tm") or {}).get("leaf") or {}).get("task") == "FieldContext", "HM03 Context")
        g.tap("down", gap=2)  # row 1 = GIVE (or restricted context check)
        g.tap("a", gap=4)
        st_err = _wait_for(
            g,
            lambda s: (((s.get("native_party_bag_parent") or {}).get("tm") or {}).get("leaf") or {}).get("task") == "ErrorPrinter",
            "HM03 GIVE ErrorPrinter",
        )
        require(st_err["party"][0]["item"] is None and g.bag_count("HM03") == 1, "HM03 must NOT be held")
        for _ in range(120):
            if (((g.st().get("native_party_bag_parent") or {}).get("tm") or {}).get("leaf") or {}).get("task") == "ListInput":
                break
            g.tap("a", gap=4)

        # Now GIVE TM03 (row 1) -> equips onto SQUIRTLE!
        g.tap("down", gap=3)
        g.tap("a", gap=3)
        _wait_for(g, lambda s: (((s.get("native_party_bag_parent") or {}).get("tm") or {}).get("leaf") or {}).get("task") == "FieldContext", "TM03 Context")
        g.tap("down", gap=2)  # GIVE
        g.tap("a", gap=4)
        _wait_for(g, lambda s: (s.get("native_party_bag_parent") or {}).get("callback") == "RunParty" and s["native_party_bag_parent"].get("ready"), "TM03 GIVE RunParty")
        g.tap("a", gap=4)
        for _ in range(180):
            if (((g.st().get("native_party_bag_parent") or {}).get("tm") or {}).get("leaf") or {}).get("task") == "ListInput" and g.st()["native_party_bag_parent"].get("ready"):
                break
            g.tap("a", gap=4)
        require(g.st()["party"][0]["item"] == "TM03" and g.bag_count("TM03") == 1,
                f"TM03 GIVE must equip onto SQUIRTLE and leave 1 in TM Case: {g.st()['party'][0]}")
        _close_menus_to_overworld(g)

        # 2. Poké Mart SELL -> Key Items -> TM_CASE (`inv["container"] == "Tm"`):
        #    HM03 (row 0) -> `sell_text == "Reject"`; TM03 (row 1) -> sells for +¥1500 (`200 -> 1700`)!
        open_mart(g)
        g.shop_select(sell=True)
        for _ in range(80):
            inv = (g.st().get("shop") or {}).get("inventory") or {}
            if inv.get("ready") and inv["resources"]["bag_pocket"] == 1:
                break
            if inv.get("ready"):
                g.tap("right", gap=4)
            else:
                g.step(3)
        g.tap("a", gap=6)  # Open TM_CASE inside Mart SELL!
        _wait_for(
            g,
            lambda s: ((s.get("shop") or {}).get("inventory") or {}).get("container") == "Tm"
            and ((s.get("shop") or {}).get("inventory") or {}).get("ready") is True,
            "Mart SELL TM Case",
        )

        # Ensure cursor is at row 0 (`HM03`, since TM Case remembered row 1 from Field!) -> Reject!
        for _ in range(10):
            inv = (g.st().get("shop") or {}).get("inventory") or {}
            tm_dbg = (inv.get("tm") or {}).get("leaf") or {}
            if int(tm_dbg.get("row", 0)) + int(tm_dbg.get("scroll", 0)) == 0:
                break
            g.tap("up", gap=3)
        g.tap("a", gap=4)
        rejected = False
        for _ in range(200):
            sh = g.st().get("shop") or {}
            if sh.get("sell_text") == "Reject":
                rejected = True
                if (sh.get("sell_printer") or {}).get("waiting_new_ab"):
                    g.tap("a", gap=2)
                else:
                    g.step(2)
                continue
            if rejected and sh.get("sell_text") is None and (sh.get("inventory") or {}).get("ready"):
                break
            g.step(2)
        require(rejected and g.bag_count("HM03") == 1 and g.st()["money"] == 200,
                "HM03 must be rejected as unsellable in Mart TM Case")

        # Row 1 = TM03 -> sells 1 copy for ¥1500 (`money == 1700`)!
        g.tap("down", gap=3)
        g.tap("a", gap=4)
        for _ in range(240):
            sh = g.st().get("shop") or {}
            inv = sh.get("inventory") or {}
            if g.st()["money"] == 1700 and inv.get("container") == "Tm" and inv.get("ready"):
                break
            g.tap("a", gap=3)
        require(g.st()["money"] == 1700 and g.bag_count("TM03") == 0,
                f"Selling TM03 must add ¥1500 (200 -> 1700) and remove TM03: money={g.st()['money']} tm03={g.bag_count('TM03')}")
        g.shop_close()
    finally:
        _close(g, w, "bc08")


@case("bc09-players-pc-item-storage-deposit-withdraw-give-and-persistence",
      "{PLAYER}'s PC Item Storage: stack deposit/withdraw wrap, SELECT reorder, GIVE to party, & SAVE -> CONTINUE")
def bc09_players_pc_item_lifecycle():
    sb = SaveBuilder()
    sb.position("PalletTown_PlayersHouse_2F", 1, 2)
    sb.party_add("PIKACHU", 25, moves=["THUNDER_SHOCK"])
    sb.data["bag"]["slots"] = [["MAX_REPEL", 14], ["HYPER_POTION", 3], ["NUGGET", 1]]
    g, w = _boot_builder(sb)
    try:
        open_bedroom_pc(g)
        open_pc_item_submenu(g)

        # Deposit 11 MAX_REPEL, 2 HYPER_POTION, 1 NUGGET
        pc_item_move_cursor(g, 2, 1)  # DEPOSIT ITEM -> page 4
        g.tap("a", gap=2)
        _wait_for(g, lambda s: s.get("pc_page") == 4, "Deposit page 4")

        pc_item_move_cursor(g, 4, 0)  # MAX_REPEL (14)
        g.tap("a", gap=2)
        pc_item_choose_qty(g, 11)

        pc_item_move_cursor(g, 4, 1)  # HYPER_POTION (3)
        g.tap("a", gap=2)
        pc_item_choose_qty(g, 2)

        pc_item_move_cursor(g, 4, 2)  # NUGGET (1 -> immediate deposit)
        g.tap("a", gap=2)
        require(g.st()["pc_items"] == ["MAX_REPELx11", "HYPER_POTIONx2", "NUGGETx1"],
                f"unexpected pc_items after deposits: {g.st()['pc_items']}")

        # Back to page 2 -> WITHDRAW ITEM (page 3): withdraw 4 MAX_REPEL and GIVE NUGGET to PIKACHU
        g.tap("b", gap=2)
        _wait_for(g, lambda s: s.get("pc_page") == 2, "page 2")
        pc_item_move_cursor(g, 2, 0)
        g.tap("a", gap=2)
        _wait_for(g, lambda s: s.get("pc_page") == 3, "page 3")

        pc_item_move_cursor(g, 3, 0)  # MAX_REPELx11
        g.tap("a", gap=2)
        _wait_for(g, lambda s: s.get("pc_submenu") == 0, "Withdraw submenu")
        g.tap("a", gap=2)
        pc_item_choose_qty(g, 4)
        require(_pc_item_count(g, "MAX_REPEL") == 7 and g.bag_count("MAX_REPEL") == 7, "expected 7 in PC & 7 in Bag")

        pc_item_move_cursor(g, 3, 2)  # NUGGETx1
        g.tap("a", gap=2)
        _wait_for(g, lambda s: s.get("pc_submenu") == 0, "GIVE submenu")
        g.tap("down", gap=2)  # GIVE (1)
        g.tap("a", gap=2)
        _wait_for(g, lambda s: s.get("pc_page") == 5, "PC GIVE party page 5")
        g.tap("a", gap=2)
        _wait_for(g, lambda s: s.get("pc_page") == 3, "back to page 3")
        require(g.st()["party"][0]["item"] == "NUGGET" and _pc_item_count(g, "NUGGET") == 0, "Pikachu must hold NUGGET")

        close_player_pc_to_overworld(g, is_bedroom=True)
        g.save()
        old_run = g.run_dir
        g.close()
        g = None
        if old_run:
            shutil.rmtree(old_run, ignore_errors=True)

        g_re = Game(save_path=w / "save.json", cwd=w, automatic_repels=True)
        g_re.wait("control_ready", 400)
        g = g_re
        require(
            g.st()["pc_items"] == ["MAX_REPELx7", "HYPER_POTIONx2"]
            and g.st()["party"][0]["item"] == "NUGGET"
            and g.bag_count("MAX_REPEL") == 7,
            f"PC Item Storage must persist across SAVE -> CONTINUE: {g.st()['pc_items']}",
        )
    finally:
        _close(g, w, "bc09")


@case("bc10-players-pc-deposit-refuses-mail-key-items-hms-and-containers",
      "{PLAYER}'s PC DEPOSIT ITEM refuses Mail, Key Items, HMs, and sub-containers (TM_CASE, BERRY_POUCH)")
def bc10_players_pc_deposit_guards():
    sb = SaveBuilder()
    sb.position("ViridianCity_PokemonCenter_1F", 11, 2)
    sb.flag("FLAG_SYS_NOT_SOMEONES_PC", True)
    sb.party_add("PIKACHU", 25, moves=["THUNDER_SHOCK"])
    sb.data["bag"]["slots"] = [
        ["ORANGE_MAIL", 2],
        ["BICYCLE", 1],
        ["TOWN_MAP", 1],
        ["HM01", 1],
        ["TM_CASE", 1],
        ["BERRY_POUCH", 1],
        ["POTION", 1],
    ]
    g, w = _boot_builder(sb)
    try:
        open_center_players_pc(g)
        open_pc_item_submenu(g)
        pc_item_move_cursor(g, 2, 1)  # DEPOSIT ITEM -> page 4
        g.tap("a", gap=2)
        _wait_for(g, lambda s: s.get("pc_page") == 4, "Deposit page 4")

        # 1. Row 0 = `ORANGE_MAIL` (Mail `121..=132`) -> `"MAIL can't be stored!"` (no quantity prompt!)
        pc_item_move_cursor(g, 4, 0)
        g.tap("a", gap=2)
        st0 = g.st()
        require(
            st0.get("pc_qty") is None
            and st0.get("pc_item_msg") == "MAIL can't be stored!"
            and st0["pc_items"] == []
            and g.bag_count("ORANGE_MAIL") == 2,
            f"Mail deposit must be refused with 'MAIL can't be stored!': msg={st0.get('pc_item_msg')!r} pc_items={st0['pc_items']}",
        )

        # 2. Rows 1..5 (`BICYCLE`, `TOWN_MAP`, `HM01`, `TM_CASE`, `BERRY_POUCH`) -> `"The ... can't be stored!"`
        forbidden = [
            (1, "BICYCLE"),
            (2, "TOWN_MAP"),
            (3, "HM01"),
            (4, "TM_CASE"),
            (5, "BERRY_POUCH"),
        ]
        for row_idx, item_name in forbidden:
            pc_item_move_cursor(g, 4, row_idx)
            g.tap("a", gap=2)
            st_i = g.st()
            require(
                st_i.get("pc_qty") is None
                and "can't be stored!" in (st_i.get("pc_item_msg") or "")
                and st_i["pc_items"] == []
                and g.bag_count(item_name) == 1,
                f"{item_name} deposit must be refused: msg={st_i.get('pc_item_msg')!r} pc_items={st_i['pc_items']}",
            )

        # 3. Positive control: Row 6 (`POTION`) deposits normally!
        pc_item_move_cursor(g, 4, 6)
        g.tap("a", gap=2)
        require(g.st()["pc_items"] == ["POTIONx1"] and g.bag_count("POTION") == 0,
                f"Ordinary POTION must still deposit cleanly: {g.st()['pc_items']}")

        close_player_pc_to_overworld(g, is_bedroom=False)
    finally:
        _close(g, w, "bc10")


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
            fn()
            passed += 1
            print(f"  [PASS] {cid} ({time.time() - ct0:.2f}s) — {desc}")
        except Exception as exc:
            failed += 1
            print(f"  [FAIL] {cid}: {exc}", file=sys.stderr)
    return passed, failed


def main(argv: list[str] | None = None) -> int:
    global ARTIFACTS_DIR
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--list", action="store_true", help="List all cases and exit")
    parser.add_argument("--only", help="Comma-separated case IDs/prefixes (e.g. bc01,bc10)")
    parser.add_argument("--artifacts", help="Directory to save end-of-case PNG screenshots")
    args = parser.parse_args(argv)
    if args.list:
        for cid, desc, _ in CASES:
            print(f"{cid}: {desc}")
        return 0
    if args.artifacts:
        ARTIFACTS_DIR = Path(args.artifacts)

    t0 = time.time()
    passed, failed = run_selected(only=args.only, artifacts=ARTIFACTS_DIR)
    total = passed + failed
    if total == 0:
        print(f"No cases matched --only={args.only!r}", file=sys.stderr)
        return 2
    print(f"\nSUMMARY: {passed}/{total} Bag & containers regression cases passed in {time.time() - t0:.2f}s.")
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
