#!/usr/bin/env python3
"""Dedicated FireRed (US BPRE v1.0) Celadon Game Corner Regression Suite (`gc01`–`gc10`).

Verifies end-to-end controller-driven Celadon Game Corner, Celadon Restaurant,
Slot Machine (`src/slot_machine.c`), Rocket Poster / Hideout stairwell, and
Prize Room (`data/maps/CeladonCity_GameCorner*/scripts.inc`) behavior against
`pret/pokefirered` and retail Pokémon FireRed (BPRE v1.0):
- `gc01`: Missing `COIN_CASE` / `FLAG_GOT_COIN_CASE` refusals across playable
          slot machines, hidden floor coins, Coin Clerk, and Prize Clerks,
          followed by receiving `COIN_CASE` in `CeladonCity_Restaurant` (with
          repeat-talk non-duplication and post-gift floor-coin pickup).
- `gc02`: Coin Purchase Clerk (`50 COINS` ¥1,000, `500 COINS` ¥10,000, `EXIT` /
          `B` cancel, insufficient money at ¥999 & ¥9,999, and `9,999` Coin Case
          capacity boundaries at `9,499` vs `9,500` and `9,949` vs `9,950`).
- `gc03`: Hidden floor coins (`10`, `20`, `40`, `100` denominations, hidden-item
          flags preventing re-pickup, exact `9,999` fit vs overflow refusal) and
          all 3 NPC/sign-occupied unusable slot machines (`(5,8)`, `(12,8)`, `(17,6)`).
- `gc04`: Playable Slot Machine (`mode == "slots"`): 1-coin (`DOWN` + `A`),
          2-coin (`DOWN`x2 + `A`), and max 3-coin (`R` in `LR` button mode) spins
          stopping all 3 reels with `A`, `B -> NO` cancel, and `B -> YES` refund
          of an unspun partial bet back to `st["coins"]`.
- `gc05`: Slot Machine 1-coin bust (`1 -> 0` coins) auto-transitioning through
          `"NoCoins"` (`OutOfCoins`) back to `"overworld"`, plus `0`-coin entry
          immediately exiting via `"NoCoins"` without allowing a wager.
- `gc06`: Rocket Grunt (`TRAINER_TEAM_ROCKET_GRUNT_7`) battle at `(11, 2)`,
          `FLAG_HIDE_GAME_CORNER_ROCKET` departure, Poster switch at `(11, 1)`
          setting `FLAG_OPENED_ROCKET_HIDEOUT` + `(15, 2)` stairs metatile, and
          walking down into `RocketHideout_B1F`.
- `gc07`: Prize Clerk 1 (Battle/Held Items at `(2, 4)`): insufficient coins
          (`799` for `SMOKE_BALL`), `NO` & `NO THANKS` cancels, redemptions of
          `SMOKE_BALL` (`800`), `MIRACLE_SEED` (`1000`), and `YELLOW_FLUTE` (`1600`),
          and full 42-slot `ITEMS` pocket refusal without coin loss.
- `gc08`: Prize Clerk 3 (TMs at `(6, 4)`): redemptions of `TM23` (`3500`),
          `TM24` (`4000`), `TM30` (`4500`), `TM13` (`4000`), and `TM35` (`4000`),
          move-name prompts, `NO` cancel, short-coin refusal, and `TM_CASE` counts.
- `gc09`: Prize Clerk 2 (Pokémon at `(4, 4)` with `< 6` party mons): FireRed
          BPRE exclusive roster (`ABRA` Lv9 `180`, `CLEFAIRY` Lv8 `500`,
          `DRATINI` Lv18 `2800`, `SCYTHER` Lv25 `5500`, `PORYGON` Lv26 `9999`),
          declining nickname (`B`), species/level/moveset & coin verification.
- `gc10`: Prize Clerk 2 with a full 6-mon party: PC Box transfer (`DRATINI` Lv18
          `2800` coins -> `sum(st["boxed"])` +1 & Pokédex caught while party
          stays unchanged) vs all `14 x 30` (`420`) PC slots full refusal with
          `0` coins deducted.

Usage:
    SDL_AUDIODRIVER=dummy python3 -B firered/scripts/game_corner_regression.py --list
    SDL_AUDIODRIVER=dummy python3 -B firered/scripts/game_corner_regression.py [--only gc01,gc04] [--artifacts DIR]
"""

import argparse
import json
import os
import shutil
import sys
import time
from collections.abc import Callable
from pathlib import Path

os.environ.setdefault("SDL_AUDIODRIVER", "dummy")

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))

from frlg import Game, ensure_binary, new_run_dir, require  # noqa: E402
import playthrough_frlg as p  # noqa: E402
from sapphire_playthrough import scene  # noqa: E402
from save_builder import SaveBuilder  # noqa: E402

CASES: list[tuple[str, str, Callable[[], None]]] = []
ARTIFACTS_DIR: Path | None = None

COIN_CLERK_ROWS = ["50 COINS", "500 COINS", "EXIT"]
ITEM_PRIZE_ROWS = ["SMOKE BALL", "MIRACLE SEED", "CHARCOAL", "MYSTIC WATER", "YELLOW FLUTE", "NO THANKS"]
MON_PRIZE_ROWS = ["ABRA", "CLEFAIRY", "DRATINI", "SCYTHER", "PORYGON", "NO THANKS"]
TM_PRIZE_ROWS = ["TM13", "TM23", "TM24", "TM30", "TM35", "NO THANKS"]


def case(cid: str, desc: str):
    def deco(fn: Callable[[], None]):
        CASES.append((cid, desc, fn))
        return fn
    return deco


def _boot_builder(sb: SaveBuilder, *, prefix: str = "frlg-gc-", automatic_repels: bool = False) -> tuple[Game, Path]:
    work = new_run_dir(prefix)
    sav = work / "save.json"
    sb.write(sav)
    g = Game(save_path=sav, cwd=work, automatic_repels=automatic_repels)
    g.wait("control_ready", 400)
    return g, work


def _close(g: Game | None, work: Path, cid: str | None = None):
    try:
        if g is not None:
            try:
                if cid and ARTIFACTS_DIR is not None:
                    ARTIFACTS_DIR.mkdir(parents=True, exist_ok=True)
                    g.cmd(cmd="capture_frame", path=str((ARTIFACTS_DIR / f"{cid}.png").resolve()))
            finally:
                g.close()
                if getattr(g, "run_dir", None) is not None:
                    shutil.rmtree(g.run_dir, ignore_errors=True)
    finally:
        shutil.rmtree(work, ignore_errors=True)


def _all_flags(st: dict) -> set[str]:
    return set(st.get("flags") or ()) | set(st.get("native_flags") or ())


def _choice_cursor(st: dict) -> int | None:
    choice = (st.get("field_interaction") or {}).get("yes_no") or {}
    window = (st.get("native_field_message") or {}).get("yes_no") or {}
    if choice.get("input_ready") and window.get("visible_shown"):
        return int(window["cursor"])
    return int(st["dchoice_cursor"]) if st.get("dchoice_live") else None


def _slot_machine(st: dict) -> dict:
    raw = st.get("slot_machine") or {}
    if isinstance(raw.get("machine"), dict):
        return raw["machine"]
    return raw if "betting_input_ready" in raw or "main" in raw else {}


def _wait_overworld(g: Game, *, tries: int = 400) -> dict:
    for _ in range(tries):
        st = g.st()
        if st["mode"] == "overworld" and not st.get("script") and not st.get("locked") and not st.get("mchoice"):
            return st
        g.step(2)
    raise AssertionError(f"did not settle to unlocked overworld: {g.st()}")


def _open_counter_mchoice(
    g: Game,
    stand: tuple[int, int],
    facing: str,
    expected_rows: list[str],
) -> list[str]:
    if (g.st()["x"], g.st()["y"]) != stand:
        g.nav_to(stand[0], stand[1], tries=80)
    g.face(facing)
    g.tap("a", gap=2)
    texts: list[str] = []
    scene(g, texts, [], stop_when=lambda st: bool(st.get("mchoice")))
    mc = g.st().get("mchoice") or {}
    require(mc.get("items") == expected_rows and mc.get("cursor") == 0,
            f"expected multichoice {expected_rows} at cursor 0, got {mc}")
    g.step(8)
    return texts


def _move_mchoice_cursor(g: Game, target_row: int):
    for _ in range(30):
        mc = g.st().get("mchoice") or {}
        require(mc, f"multichoice closed before reaching row {target_row}")
        cur = int(mc["cursor"])
        if cur == target_row:
            return
        g.tap("down" if cur < target_row else "up", gap=2)
    raise AssertionError(f"failed to move mchoice cursor to {target_row}: {g.st().get('mchoice')}")


def _coin_clerk_choose(g: Game, row: int | None) -> str:
    """Talk to the Game Corner Coin Clerk at `(6, 4)` up and pick `row` (`None` = press `B`)."""
    texts = _open_counter_mchoice(g, (6, 4), "up", COIN_CLERK_ROWS)
    require(g.st().get("money_box") is not None, "Coin Clerk must display money box")
    if row is None:
        g.tap("b", gap=2)
    else:
        _move_mchoice_cursor(g, row)
        g.tap("a", gap=2)
    scene(g, texts, [])
    st = _wait_overworld(g)
    require(st.get("money_box") is None and not st.get("mchoice"), "Coin Clerk must hide boxes on exit")
    return " ".join(" ".join(texts).split())


def _prize_clerk_redeem(
    g: Game,
    stand_x: int,
    expected_rows: list[str],
    row: int | None,
    *,
    confirm: bool = True,
    is_mon: bool = False,
    expect_success: bool = True,
) -> str:
    """Drive a Prize Room clerk interaction at `(stand_x, 4)` facing `up` with real inputs."""
    texts = _open_counter_mchoice(g, (stand_x, 4), "up", expected_rows)
    if row is None:
        g.tap("b", gap=2)
        scene(g, texts, [])
        _wait_overworld(g)
        return " ".join(" ".join(texts).split())

    _move_mchoice_cursor(g, row)
    g.tap("a", gap=2)
    if row == len(expected_rows) - 1:
        scene(g, texts, [])
        _wait_overworld(g)
        return " ".join(" ".join(texts).split())

    scene(g, texts, [], stop_when=lambda st: _choice_cursor(st) is not None)
    require(_choice_cursor(g.st()) == 0, f"expected prize YES/NO confirm cursor 0, got {texts}")
    if not confirm:
        g.tap("b", gap=2)
        scene(g, texts, [])
        _wait_overworld(g)
        return " ".join(" ".join(texts).split())

    g.tap("a", gap=2)  # YES on "So, you want the ...?"
    if is_mon and expect_success:
        scene(
            g,
            texts,
            [],
            stop_when=lambda st: _choice_cursor(st) is not None
            and any("nickname" in t.lower() for t in texts),
        )
        require(_choice_cursor(g.st()) == 0, f"expected nickname YES/NO prompt, got {texts}")
        g.tap("b", gap=2)  # Decline nickname (`NO`)

    scene(g, texts, [])
    _wait_overworld(g)
    return " ".join(" ".join(texts).split())


def _wait_slots_betting(g: Game, *, tries: int = 500) -> dict:
    for _ in range(tries):
        st = g.st()
        m = _slot_machine(st)
        if st["mode"] == "slots" and m.get("betting_input_ready") is True:
            return m
        g.step(2)
    raise AssertionError(f"slot machine never reached betting_input_ready: {g.st().get('slot_machine')}")


def _stop_three_reels(g: Game):
    """Stop reels 0, 1, and 2 in order once each reel reaches `Spinning` (`main_state == 3`, `input_ready`)."""
    for expected_reel in range(3):
        for _ in range(400):
            st = g.st()
            m = _slot_machine(st)
            if (
                st["mode"] == "slots"
                and m.get("main") == "Game"
                and m.get("main_state") == 3
                and m.get("input_ready") is True
                and m.get("current_reel") == expected_reel
            ):
                break
            g.step(2)
        else:
            raise AssertionError(
                f"reel {expected_reel} never became stoppable: {g.st().get('slot_machine')}"
            )
        g.tap("a", gap=2)


def _leave_south_to_celadon(g: Game, stand_x: int, stand_y: int):
    """Walk to the indoor south doorway stand and step south out to `CeladonCity`."""
    g.nav_to(stand_x, stand_y, tries=80)
    g.face("down")
    for _ in range(10):
        if g.st()["map"] == "CeladonCity":
            _wait_overworld(g)
            return
        g.d.press("down")
        g.step(20)
    raise AssertionError(f"failed to exit south to CeladonCity from ({stand_x}, {stand_y}): {g.pos()}")


def _wait_spin_resolution(g: Game, *, tries: int = 900) -> tuple[str, dict]:
    """Wait until a stopped spin finishes Lose/Win payout and reaches either `betting_input_ready` or `NoCoins`."""
    for _ in range(tries):
        st = g.st()
        m = _slot_machine(st)
        if st["mode"] != "slots":
            return "exited", st
        if m.get("betting_input_ready") is True and st["coins"] > 0:
            return "betting", st
        if m.get("main") == "NoCoins" and m.get("main_state") == 2 and m.get("input_ready") is True:
            return "no_coins", st
        g.step(3)
    raise AssertionError(f"slot spin never resolved: {g.st().get('slot_machine')}")


def _open_slot_machine(g: Game, stand: tuple[int, int] = (1, 7), facing: str = "left", *, play: bool = True) -> str:
    if (g.st()["x"], g.st()["y"]) != stand:
        g.nav_to(stand[0], stand[1], tries=80)
    g.face(facing)
    g.tap("a", gap=2)
    texts: list[str] = []
    scene(g, texts, [], stop_when=lambda st: _choice_cursor(st) is not None or st["mode"] == "slots")
    require(_choice_cursor(g.st()) == 0, f"slot machine must ask YES/NO to play: {texts}")
    if not play:
        g.tap("b", gap=2)
        scene(g, texts, [])
        _wait_overworld(g)
        return " ".join(" ".join(texts).split())
    g.tap("a", gap=2)  # YES -> smiley icon field effect -> playslotmachine
    for _ in range(400):
        st = g.st()
        if st["mode"] == "slots":
            return " ".join(" ".join(texts).split())
        g.step(2)
    raise AssertionError(f"slot machine never entered mode=='slots': {g.st()}")


# ── Cases gc01 – gc10 ────────────────────────────────────────────────────────


@case(
    "gc01-missing-coin-case-refusals-and-restaurant-gift",
    "Slot machine, hidden floor coins, Coin Clerk, and Prize Clerk refuse without COIN_CASE; Celadon Restaurant man gifts COIN_CASE once",
)
def gc01_missing_coin_case_refusals_and_restaurant_gift():
    sb = SaveBuilder()
    sb.party_add("PIKACHU", 40, moves=["THUNDERBOLT", "QUICK_ATTACK"])
    sb.money(20000)
    sb.coins(0)
    sb.position("CeladonCity_GameCorner", 6, 6)
    g, work = _boot_builder(sb)
    try:
        st0 = g.st()
        require(
            g.bag_count("COIN_CASE") == 0 and "FLAG_GOT_COIN_CASE" not in _all_flags(st0),
            f"must start without COIN_CASE or FLAG_GOT_COIN_CASE: bag={st0['bag']} flags={st0['flags']}",
        )

        # 1. Playable slot machine `(0, 7)` refuses without FLAG_GOT_COIN_CASE
        g.nav_to(1, 7, tries=80)
        g.face("left")
        slot_refusal = g.interact()
        require(
            "coin case" in slot_refusal.lower() and g.st()["mode"] == "overworld",
            f"slot machine must refuse without Coin Case: {slot_refusal!r}",
        )

        # 2. Hidden floor coins `(2, 4)` (`10 COINS`) refuse without COIN_CASE and leave flag unset
        g.nav_to(2, 5, tries=80)
        g.face("up")
        floor_refusal = g.interact()
        st_after_floor = g.st()
        require(
            "10 coins" in floor_refusal.lower()
            and "nothing to put them in" in floor_refusal.lower()
            and st_after_floor["coins"] == 0
            and "FLAG_HIDDEN_ITEM_CELADON_CITY_GAME_CORNER_COINS" not in _all_flags(st_after_floor),
            f"hidden floor coins must refuse and remain uncollected without Coin Case: {floor_refusal!r}",
        )

        # 3. Coin Clerk `(6, 2)` behind `(6, 3)` refuses `50 COINS` without deducting money
        clerk_refusal = _coin_clerk_choose(g, 0)
        st_after_clerk = g.st()
        require(
            "coin case" in clerk_refusal.lower()
            and st_after_clerk["money"] == 20000
            and st_after_clerk["coins"] == 0,
            f"Coin Clerk must refuse without deducting money: {clerk_refusal!r}, {st_after_clerk['money']}",
        )

        # 4. Walk out to CeladonCity -> enter Prize Room -> Prize Clerk refuses immediately
        _leave_south_to_celadon(g, 9, 12)
        p.enter_warp(g, (39, 20), "up", expect_map="CeladonCity_GameCorner_PrizeRoom")
        g.nav_to(4, 4, tries=80)
        g.face("up")
        prize_refusal = g.interact()
        require(
            "coin case" in prize_refusal.lower() and g.st().get("mchoice") is None,
            f"Prize Clerk must refuse without Coin Case: {prize_refusal!r}",
        )

        # 5. Walk out to CeladonCity -> enter CeladonCity_Restaurant -> talk to Coin Case Man at `(1, 2)`
        _leave_south_to_celadon(g, 4, 7)
        p.enter_warp(g, (37, 29), "up", expect_map="CeladonCity_Restaurant")
        g.nav_to(2, 2, tries=80)
        g.face("left")
        gift_text = g.interact()
        st_gift = _wait_overworld(g)
        require(
            "coin case" in gift_text.lower()
            and g.bag_count("COIN_CASE") == 1
            and "FLAG_GOT_COIN_CASE" in _all_flags(st_gift),
            f"Restaurant man must award COIN_CASE and set FLAG_GOT_COIN_CASE: {gift_text!r}",
        )

        # Repeat talk must not duplicate COIN_CASE
        g.face("left")
        repeat_text = g.interact()
        require(
            "win it back" in repeat_text.lower() and g.bag_count("COIN_CASE") == 1,
            f"repeat talk to Coin Case Man must not duplicate COIN_CASE: {repeat_text!r}",
        )

        # 6. Return to Game Corner and confirm the previously refused `(2, 4)` floor coins now collect cleanly
        _leave_south_to_celadon(g, 6, 8)
        p.enter_warp(g, (34, 21), "up", expect_map="CeladonCity_GameCorner")
        g.nav_to(2, 5, tries=80)
        g.face("up")
        pickup_text = g.interact()
        st_picked = _wait_overworld(g)
        require(
            "put the coins away" in pickup_text.lower()
            and st_picked["coins"] == 10
            and "FLAG_HIDDEN_ITEM_CELADON_CITY_GAME_CORNER_COINS" in _all_flags(st_picked),
            f"floor coin pickup after receiving COIN_CASE failed: {pickup_text!r}, coins={st_picked['coins']}",
        )
    finally:
        _close(g, work, "gc01")


@case(
    "gc02-coin-clerk-buy-50-500-short-money-and-9999-cap",
    "Coin Clerk `50 COINS` (-¥1,000/+50), `500 COINS` (-¥10,000/+500), ¥999/¥9,999 money refusals, and 9,999 cap boundaries",
)
def gc02_coin_clerk_buy_50_500_short_money_and_9999_cap():
    # 1. Buy 50 (+50/-¥1,000), buy 500 (+500/-¥10,000), EXIT/B cancel, and ¥999 refusal on 50 COINS
    sb1 = SaveBuilder()
    sb1.party_add("PIKACHU", 30)
    sb1.give_item("COIN_CASE", 1)
    sb1.flag("FLAG_GOT_COIN_CASE", True)
    sb1.money(11999)
    sb1.coins(0)
    sb1.position("CeladonCity_GameCorner", 6, 4)
    g1, work1 = _boot_builder(sb1)
    try:
        # Cancel via B and via EXIT (row 2)
        cancel_b = _coin_clerk_choose(g1, None)
        require("come play sometime" in cancel_b.lower() and g1.st()["money"] == 11999 and g1.st()["coins"] == 0,
                f"B cancel changed balances: {cancel_b!r}")
        cancel_exit = _coin_clerk_choose(g1, 2)
        require("come play sometime" in cancel_exit.lower() and g1.st()["money"] == 11999 and g1.st()["coins"] == 0,
                f"EXIT row changed balances: {cancel_exit!r}")

        # Buy 50 COINS (row 0): 11999 -> 10999, coins 0 -> 50
        buy50 = _coin_clerk_choose(g1, 0)
        require("here are your coins" in buy50.lower() and g1.st()["money"] == 10999 and g1.st()["coins"] == 50,
                f"50 COINS purchase mismatch: {buy50!r}, money={g1.st()['money']}, coins={g1.st()['coins']}")

        # Buy 500 COINS (row 1): 10999 -> 999, coins 50 -> 550
        buy500 = _coin_clerk_choose(g1, 1)
        require("here are your coins" in buy500.lower() and g1.st()["money"] == 999 and g1.st()["coins"] == 550,
                f"500 COINS purchase mismatch: {buy500!r}, money={g1.st()['money']}, coins={g1.st()['coins']}")

        # Insufficient money (¥999 < ¥1,000) for 50 COINS
        short50 = _coin_clerk_choose(g1, 0)
        require("afford the coins" in short50.lower() and g1.st()["money"] == 999 and g1.st()["coins"] == 550,
                f"¥999 must refuse 50 COINS: {short50!r}")
    finally:
        _close(g1, work1)

    # 2. Insufficient money (¥9,999 < ¥10,000) for 500 COINS, while 50 COINS still succeeds
    sb2 = SaveBuilder()
    sb2.party_add("PIKACHU", 30)
    sb2.give_item("COIN_CASE", 1)
    sb2.flag("FLAG_GOT_COIN_CASE", True)
    sb2.money(9999)
    sb2.coins(100)
    sb2.position("CeladonCity_GameCorner", 6, 4)
    g2, work2 = _boot_builder(sb2)
    try:
        short500 = _coin_clerk_choose(g2, 1)
        require("afford the coins" in short500.lower() and g2.st()["money"] == 9999 and g2.st()["coins"] == 100,
                f"¥9,999 must refuse 500 COINS: {short500!r}")
    finally:
        _close(g2, work2)

    # 3. 9,999 Coin Case capacity boundaries:
    #    - 9500 refuses +500 (`checkcoins >= 9500`), succeeds +50 -> 9550
    #    - 9499 accepts +500 -> exact 9999 (`checkcoins < 9500`)
    #    - 9950 refuses +50 (`checkcoins >= 9950`) vs 9949 accepts +50 -> exact 9999
    for start_coins, row, expect_full, end_coins, cost in (
        (9500, 1, True, 9500, 0),
        (9499, 1, False, 9999, 10000),
        (9950, 0, True, 9950, 0),
        (9949, 0, False, 9999, 1000),
    ):
        sb3 = SaveBuilder()
        sb3.party_add("PIKACHU", 30)
        sb3.give_item("COIN_CASE", 1)
        sb3.flag("FLAG_GOT_COIN_CASE", True)
        sb3.money(25000)
        sb3.coins(start_coins)
        sb3.position("CeladonCity_GameCorner", 6, 4)
        is_last = (start_coins, row) == (9949, 0)
        g3, work3 = _boot_builder(sb3)
        try:
            reply = _coin_clerk_choose(g3, row)
            st3 = g3.st()
            if expect_full:
                require("coin case is full" in reply.lower(), f"expected full Coin Case at {start_coins} row {row}: {reply!r}")
            else:
                require("here are your coins" in reply.lower(), f"expected success at {start_coins} row {row}: {reply!r}")
            require(
                st3["coins"] == end_coins and st3["money"] == 25000 - cost,
                f"cap boundary ({start_coins}, row={row}) -> coins={st3['coins']} (want {end_coins}), money={st3['money']}",
            )
            if is_last:
                # At 9,999, even +50 is refused
                reply_at_cap = _coin_clerk_choose(g3, 0)
                require("coin case is full" in reply_at_cap.lower() and g3.st()["coins"] == 9999 and g3.st()["money"] == 24000,
                        f"at 9999 coins +50 must refuse: {reply_at_cap!r}")
        finally:
            _close(g3, work3, "gc02" if is_last else None)


@case(
    "gc03-hidden-floor-coins-and-unusable-machines",
    "Pick up hidden floor coin spots (10/20/40/100, no re-pickup, 9,999 cap check) and verify all 3 unusable slot machines",
)
def gc03_hidden_floor_coins_and_unusable_machines():
    # 1. Hidden floor coin pickups across all 4 denominations + re-pickup prevention + 3 unusable machines
    sb1 = SaveBuilder()
    sb1.party_add("PIKACHU", 35)
    sb1.give_item("COIN_CASE", 1)
    sb1.flag("FLAG_GOT_COIN_CASE", True)
    sb1.coins(0)
    sb1.position("CeladonCity_GameCorner", 2, 5)
    g1, work1 = _boot_builder(sb1)
    try:
        spots = [
            ((2, 5), "up", 10, "FLAG_HIDDEN_ITEM_CELADON_CITY_GAME_CORNER_COINS"),       # (2, 4)
            ((3, 9), "up", 10, "FLAG_HIDDEN_ITEM_CELADON_CITY_GAME_CORNER_COINS_2"),     # (3, 8)
            ((2, 12), "up", 20, "FLAG_HIDDEN_ITEM_CELADON_CITY_GAME_CORNER_COINS_3"),    # (2, 11)
            ((16, 5), "right", 40, "FLAG_HIDDEN_ITEM_CELADON_CITY_GAME_CORNER_COINS_10"),  # (17, 5)
            ((15, 12), "down", 100, "FLAG_HIDDEN_ITEM_CELADON_CITY_GAME_CORNER_COINS_11"),  # (15, 13)
        ]
        expected_total = 0
        for stand, facing, delta, flag_name in spots:
            g1.nav_to(stand[0], stand[1], tries=80)
            g1.face(facing)
            txt = g1.interact()
            st = _wait_overworld(g1)
            expected_total += delta
            require(
                f"found {delta} coins" in txt.lower()
                and st["coins"] == expected_total
                and flag_name in _all_flags(st),
                f"hidden coin at {stand} facing {facing} failed: txt={txt!r}, coins={st['coins']}, want={expected_total}",
            )

        # Re-pressing A on an already collected hidden coin tile does nothing and grants 0 coins
        g1.face("down")
        g1.tap("a", gap=4)
        st_repeat = _wait_overworld(g1)
        require(st_repeat["coins"] == 180 and st_repeat["mode"] == "overworld",
                f"collected hidden coin must not re-trigger: {st_repeat['coins']}")

        # Verify all 3 unusable machines stay in dialogue/overworld and never open `slots`
        unusable = [
            ((4, 8), "right", "out of order"),    # (5, 8) UnusableSlotMachine1
            ((13, 8), "left", "out to lunch"),    # (12, 8) UnusableSlotMachine2
            ((16, 6), "right", "someone's keys"),  # (17, 6) UnusableSlotMachine3 (normalized apostrophe check below)
        ]
        for stand, facing, needle in unusable:
            g1.nav_to(stand[0], stand[1], tries=80)
            g1.face(facing)
            msg = g1.interact().replace("’", "'").lower()
            st_u = _wait_overworld(g1)
            require(
                needle in msg and st_u["mode"] == "overworld" and _slot_machine(st_u) == {},
                f"unusable machine from {stand} {facing} must show {needle!r} and not open slots: {msg!r}",
            )
    finally:
        _close(g1, work1)

    # 2. Hidden coin 9,999 Coin Case cap: `9989 + 10 -> 9999` succeeds, then `+10` at `(3, 8)` refuses at 9,999
    sb2 = SaveBuilder()
    sb2.party_add("PIKACHU", 35)
    sb2.give_item("COIN_CASE", 1)
    sb2.flag("FLAG_GOT_COIN_CASE", True)
    sb2.coins(9989)
    sb2.position("CeladonCity_GameCorner", 2, 5)
    g2, work2 = _boot_builder(sb2)
    try:
        # First try +20 at `(2, 11)` from `(2, 12)` up -> 9989 + 20 > 9999 -> refused, flag unset, coins stay 9989
        g2.nav_to(2, 12, tries=80)
        g2.face("up")
        over_txt = g2.interact()
        st_over = _wait_overworld(g2)
        require(
            "coin case is full" in over_txt.lower()
            and st_over["coins"] == 9989
            and "FLAG_HIDDEN_ITEM_CELADON_CITY_GAME_CORNER_COINS_3" not in _all_flags(st_over),
            f"9989 + 20 hidden coins must refuse without setting flag: {over_txt!r}",
        )

        # Now pick up +10 at `(2, 4)` from `(2, 5)` up -> exact 9,999!
        g2.nav_to(2, 5, tries=80)
        g2.face("up")
        fit_txt = g2.interact()
        st_fit = _wait_overworld(g2)
        require(
            "put the coins away" in fit_txt.lower()
            and st_fit["coins"] == 9999
            and "FLAG_HIDDEN_ITEM_CELADON_CITY_GAME_CORNER_COINS" in _all_flags(st_fit),
            f"9989 + 10 hidden coins must reach exact 9999: {fit_txt!r}, coins={st_fit['coins']}",
        )

        # At 9,999, picking up `(3, 8)` (+10) refuses and keeps coins clamped at 9,999
        g2.nav_to(3, 9, tries=80)
        g2.face("up")
        full_txt = g2.interact()
        st_full = _wait_overworld(g2)
        require(
            "coin case is full" in full_txt.lower()
            and st_full["coins"] == 9999
            and "FLAG_HIDDEN_ITEM_CELADON_CITY_GAME_CORNER_COINS_2" not in _all_flags(st_full),
            f"at 9999 coins hidden floor pickup must refuse: {full_txt!r}",
        )
    finally:
        _close(g2, work2, "gc03")


@case(
    "gc04-slot-machine-bet-1-2-3-reel-stops-and-unspun-refund",
    "Slot machine 1-coin (`DOWN`+`A`), 2-coin (`DOWN`x2+`A`), and 3-coin (`R`) spins stopping 3 reels, plus `B -> YES` unspun bet refund",
)
def gc04_slot_machine_bet_1_2_3_reel_stops_and_unspun_refund():
    sb = SaveBuilder()
    sb.data["button_mode"] = 1  # OPTIONS: BUTTON MODE = LR so R places max 3-coin bet
    sb.party_add("PIKACHU", 40)
    sb.give_item("COIN_CASE", 1)
    sb.flag("FLAG_GOT_COIN_CASE", True)
    sb.coins(50)
    sb.position("CeladonCity_GameCorner", 1, 7)
    g, work = _boot_builder(sb)
    try:
        # Declining "Want to play?" with B stays in overworld
        _open_slot_machine(g, (1, 7), "left", play=False)
        require(g.st()["mode"] == "overworld" and g.st()["coins"] == 50, "declining slot prompt must keep overworld")

        # Enter playable slot machine `(0, 7)`
        _open_slot_machine(g, (1, 7), "left", play=True)
        m0 = _wait_slots_betting(g)
        require(m0["bet"] == 0 and g.st()["coins"] == 50, f"unexpected initial slot state: {m0}")

        # 1. 1-coin spin (`DOWN` + `A`)
        g.tap("down", gap=2)
        m_bet1 = _wait_slots_betting(g)
        require(m_bet1["bet"] == 1 and g.st()["coins"] == 49, f"1-coin bet failed: bet={m_bet1['bet']} coins={g.st()['coins']}")
        g.tap("a", gap=2)
        _stop_three_reels(g)
        res1, st1 = _wait_spin_resolution(g)
        require(res1 == "betting" and st1["coins"] >= 49, f"1-coin spin did not return to betting: {res1}, {st1['coins']}")
        c1 = st1["coins"]

        # 2. 2-coin spin (`DOWN` x2 + `A`)
        g.tap("down", gap=2)
        _wait_slots_betting(g)
        g.tap("down", gap=2)
        m_bet2 = _wait_slots_betting(g)
        require(m_bet2["bet"] == 2 and g.st()["coins"] == c1 - 2, f"2-coin bet failed: bet={m_bet2['bet']} coins={g.st()['coins']}")
        g.tap("a", gap=2)
        _stop_three_reels(g)
        res2, st2 = _wait_spin_resolution(g)
        require(res2 == "betting" and st2["coins"] >= c1 - 2, f"2-coin spin did not return to betting: {res2}")
        c2 = st2["coins"]

        # 3. Max 3-coin spin via `R` (immediately deducts 3 and starts spinning without A)
        g.tap("r", gap=2)
        m_r = _slot_machine(g.st())
        require(m_r.get("bet") == 3 and g.st()["coins"] == c2 - 3,
                f"R must wager 3 coins immediately: bet={m_r.get('bet')} coins={g.st()['coins']} want={c2 - 3}")
        _stop_three_reels(g)
        res3, st3 = _wait_spin_resolution(g)
        require(res3 == "betting" and st3["coins"] >= c2 - 3, f"3-coin R spin did not return to betting: {res3}")
        c3 = st3["coins"]

        # 4. Place a 1-coin partial bet (`DOWN`), test `B -> B` (stay), then `B -> A` (`YES` quit) -> refunds 1 coin!
        g.tap("down", gap=2)
        m_part = _wait_slots_betting(g)
        require(m_part["bet"] == 1 and g.st()["coins"] == c3 - 1,
                f"partial 1-coin bet must deduct 1 coin: bet={m_part['bet']} coins={g.st()['coins']}")

        g.tap("b", gap=2)
        for _ in range(200):
            mq = _slot_machine(g.st())
            if mq.get("main") == "Quit" and mq.get("main_state") == 2 and mq.get("input_ready") is True:
                break
            g.step(2)
        else:
            raise AssertionError(f"Quit prompt never became ready: {g.st().get('slot_machine')}")

        # Cancel Quit with B -> stays in slots with bet == 1 and coins == c3 - 1
        g.tap("b", gap=2)
        m_stay = _wait_slots_betting(g)
        require(m_stay["bet"] == 1 and g.st()["coins"] == c3 - 1, "declining Quit must preserve partial bet")

        # Confirm Quit with B -> A (YES) -> refunds the unspun 1 coin and returns to overworld
        g.tap("b", gap=2)
        for _ in range(200):
            mq = _slot_machine(g.st())
            if mq.get("main") == "Quit" and mq.get("main_state") == 2 and mq.get("input_ready") is True:
                break
            g.step(2)
        g.tap("a", gap=2)
        st_exit = _wait_overworld(g)
        require(
            st_exit["mode"] == "overworld" and st_exit["coins"] == c3,
            f"quitting with unspun 1-coin bet must refund back to {c3}: got {st_exit['coins']}",
        )
    finally:
        _close(g, work, "gc04")


@case(
    "gc05-slot-machine-zero-coin-refusal-and-bust-auto-exit",
    "Spinning last 1 coin to 0 busts via `NoCoins` (`OutOfCoins`) to overworld, and re-entering at 0 coins exits via `NoCoins`",
)
def gc05_slot_machine_zero_coin_refusal_and_bust_auto_exit():
    sb = SaveBuilder()
    sb.data["button_mode"] = 1
    sb.party_add("PIKACHU", 40)
    sb.give_item("COIN_CASE", 1)
    sb.flag("FLAG_GOT_COIN_CASE", True)
    sb.coins(1)
    sb.position("CeladonCity_GameCorner", 1, 7)
    g, work = _boot_builder(sb)
    try:
        _open_slot_machine(g, (1, 7), "left", play=True)
        m0 = _wait_slots_betting(g)
        require(g.st()["coins"] == 1 and m0["bet"] == 0, f"must enter slots with 1 coin: {m0}")

        # Play 1-coin spins until coins == 0 triggers `NoCoins` (on a 1-coin last-coin bet,
        # `DOWN` drops `coins` to 0 so `slot_machine.c` auto-starts spinning without `A`!).
        for attempt in range(8):
            cur_coins = g.st()["coins"]
            g.tap("down", gap=2)
            if cur_coins > 1:
                _wait_slots_betting(g)
                g.tap("a", gap=2)
            # Stagger reel timing slightly per attempt so even an unlikely 1-line cherry win busts next spin
            if attempt:
                g.step(attempt * 5)
            _stop_three_reels(g)
            outcome, st_after = _wait_spin_resolution(g)
            if outcome == "no_coins":
                break
        else:
            raise AssertionError(f"never busted to 0 coins within 8 1-coin spins: coins={g.st()['coins']}")

        m_bust = _slot_machine(st_after)
        require(
            st_after["coins"] == 0
            and m_bust.get("main") == "NoCoins"
            and m_bust.get("stage") == "OutOfCoins"
            and m_bust.get("input_ready") is True,
            f"expected OutOfCoins / NoCoins state at 0 coins: {m_bust}",
        )
        # Acknowledge "You've run out of COINS. Game over!" with A -> auto-exits cleanly to overworld
        g.tap("a", gap=2)
        st_ow = _wait_overworld(g)
        require(st_ow["mode"] == "overworld" and st_ow["coins"] == 0, f"bust must exit to overworld at 0 coins: {st_ow}")

        # Re-enter slot machine at `coins == 0` -> immediately transitions to `NoCoins` without allowing any bet
        _open_slot_machine(g, (1, 7), "left", play=True)
        for _ in range(400):
            st_zero = g.st()
            mz = _slot_machine(st_zero)
            require(not (mz.get("bet", 0) > 0), f"0-coin machine must never accept a bet: {mz}")
            if mz.get("main") == "NoCoins" and mz.get("main_state") == 2 and mz.get("input_ready") is True:
                break
            g.step(2)
        else:
            raise AssertionError(f"0-coin slot entry did not reach NoCoins prompt: {g.st().get('slot_machine')}")

        g.tap("a", gap=2)
        st_final = _wait_overworld(g)
        require(st_final["mode"] == "overworld" and st_final["coins"] == 0,
                f"0-coin NoCoins exit failed: {st_final}")
    finally:
        _close(g, work, "gc05")


@case(
    "gc06-rocket-grunt-battle-poster-switch-and-hideout-stairs",
    "Defeat Game Corner Rocket Grunt at `(11, 2)`, push Poster switch at `(11, 1)`, and descend `(15, 2)` stairs into `RocketHideout_B1F`",
)
def gc06_rocket_grunt_battle_poster_switch_and_hideout_stairs():
    sb = SaveBuilder()
    sb.party_add("CHARIZARD", 70, moves=["FLAMETHROWER", "SLASH", "WING_ATTACK", "EARTHQUAKE"])
    sb.money(5000)
    sb.position("CeladonCity_GameCorner", 11, 5)
    g, work = _boot_builder(sb)
    try:
        st0 = g.st()
        grunt = g.npc_at(11, 2)
        require(grunt is not None and grunt.get("trainer") == "TEAM_ROCKET_GRUNT_7",
                f"expected Rocket Grunt at (11, 2): {grunt}")
        require(
            "FLAG_HIDE_GAME_CORNER_ROCKET" not in _all_flags(st0)
            and "FLAG_OPENED_ROCKET_HIDEOUT" not in _all_flags(st0)
            and g.grid()["behaviors"][2][15] != 0x6E,
            "hideout stairwell and Rocket flags must be unset before battle",
        )

        # 1. Walk to (11, 3), face up, talk to Rocket Grunt -> defeat in trainer battle -> wait for walk-off
        g.nav_to(11, 3, tries=80)
        g.face("up")
        g.tap("a", gap=2)
        intro_texts: list[str] = []
        scene(g, intro_texts, [], stop_when=g.in_battle_chain)
        g.wait("battle", 900)
        b_st = g.battle_state()
        require("GRUNT" in (b_st.get("trainer") or "").upper(), f"expected Rocket Grunt battle: {b_st}")
        g.battle_loop()

        post_texts: list[str] = []
        scene(g, post_texts, [])
        st_post = _wait_overworld(g)
        require(
            g.npc_at(11, 2) is None and "FLAG_HIDE_GAME_CORNER_ROCKET" in _all_flags(st_post),
            f"Rocket Grunt must walk off and set FLAG_HIDE_GAME_CORNER_ROCKET: flags={_all_flags(st_post)}",
        )

        # 2. Step onto `(11, 2)`, face up, press A on Poster `(11, 1)` -> opens stairwell `(15, 2)`
        g.nav_to(11, 2, tries=80)
        g.face("up")
        poster_txt = g.interact()
        st_poster = _wait_overworld(g)
        require(
            "switch behind the poster" in poster_txt.lower()
            and "FLAG_OPENED_ROCKET_HIDEOUT" in _all_flags(st_poster)
            and g.grid()["behaviors"][2][15] == 0x6E,
            f"Poster switch must set FLAG_OPENED_ROCKET_HIDEOUT and stair metatile 0x6E: {poster_txt!r}",
        )

        # 3. Walk onto `(15, 2)` stairs -> warps into `RocketHideout_B1F`
        p.enter_warp(g, (15, 2), "right", expect_map="RocketHideout_B1F")
        st_b1f = _wait_overworld(g)
        require(st_b1f["map"] == "RocketHideout_B1F", f"expected RocketHideout_B1F, got {st_b1f['map']}")
    finally:
        _close(g, work, "gc06")


@case(
    "gc07-prize-clerk-items-short-coins-and-bag-full",
    "Prize Clerk 1 (Items at `(2, 4)`): `799`-coin refusal, `NO` cancel, `SMOKE_BALL`/`MIRACLE_SEED`/`YELLOW_FLUTE` redemptions, and full-bag refusal",
)
def gc07_prize_clerk_items_short_coins_and_bag_full():
    # 1. Insufficient coins (`799 < 800` for SMOKE_BALL)
    sb1 = SaveBuilder()
    sb1.party_add("PIKACHU", 30)
    sb1.give_item("COIN_CASE", 1)
    sb1.flag("FLAG_GOT_COIN_CASE", True)
    sb1.coins(799)
    sb1.position("CeladonCity_GameCorner_PrizeRoom", 2, 4)
    g1, work1 = _boot_builder(sb1)
    try:
        short_txt = _prize_clerk_redeem(g1, 2, ITEM_PRIZE_ROWS, 0, expect_success=False)
        require(
            "need more coins" in short_txt.lower()
            and g1.st()["coins"] == 799
            and g1.bag_count("SMOKE_BALL") == 0,
            f"799 coins must refuse SMOKE_BALL (800): {short_txt!r}",
        )
    finally:
        _close(g1, work1)

    # 2. `NO` cancel, `NO THANKS` exit, then redeem SMOKE_BALL (-800), MIRACLE_SEED (-1000), YELLOW_FLUTE (-1600)
    sb2 = SaveBuilder()
    sb2.party_add("PIKACHU", 30)
    sb2.give_item("COIN_CASE", 1)
    sb2.flag("FLAG_GOT_COIN_CASE", True)
    sb2.coins(4000)
    sb2.position("CeladonCity_GameCorner_PrizeRoom", 2, 4)
    g2, work2 = _boot_builder(sb2)
    try:
        # Decline at YES/NO confirmation
        _prize_clerk_redeem(g2, 2, ITEM_PRIZE_ROWS, 0, confirm=False)
        require(g2.st()["coins"] == 4000 and g2.bag_count("SMOKE_BALL") == 0, "NO cancel must keep coins")

        # Exit via NO THANKS (row 5)
        _prize_clerk_redeem(g2, 2, ITEM_PRIZE_ROWS, 5)
        require(g2.st()["coins"] == 4000, "NO THANKS must keep coins")

        # Redeem SMOKE_BALL (row 0, 800), MIRACLE_SEED (row 1, 1000), YELLOW_FLUTE (row 4, 1600)
        for row, item_name, price, want_coins in (
            (0, "SMOKE_BALL", 800, 3200),
            (1, "MIRACLE_SEED", 1000, 2200),
            (4, "YELLOW_FLUTE", 1600, 600),
        ):
            txt = _prize_clerk_redeem(g2, 2, ITEM_PRIZE_ROWS, row)
            require(
                "obtained" in txt.lower()
                and g2.bag_count(item_name) == 1
                and g2.st()["coins"] == want_coins,
                f"failed redeeming {item_name} ({price}): txt={txt!r}, coins={g2.st()['coins']}, bag={g2.st()['bag']}",
            )

        # Remaining 600 coins (< 1000 for CHARCOAL row 2) -> refused
        short2 = _prize_clerk_redeem(g2, 2, ITEM_PRIZE_ROWS, 2, expect_success=False)
        require("need more coins" in short2.lower() and g2.st()["coins"] == 600 and g2.bag_count("CHARCOAL") == 0,
                f"600 coins must refuse CHARCOAL (1000): {short2!r}")
    finally:
        _close(g2, work2)

    # 3. Full 42-slot ITEMS pocket refusal without coin loss
    items_db = json.loads((ROOT / "assets" / "items.json").read_text())
    fillers = [
        r["name"]
        for r in items_db
        if r.get("pocket", "ITEMS") == "ITEMS"
        and r["name"] not in ("NONE", "SMOKE_BALL")
        and not r["name"].startswith("ITEM_0")
        and int(r.get("price", 0)) > 0
    ][:42]
    require(len(fillers) == 42, f"expected 42 distinct ITEMS fillers, got {len(fillers)}")

    sb3 = SaveBuilder()
    sb3.party_add("PIKACHU", 30)
    sb3.give_item("COIN_CASE", 1)
    sb3.flag("FLAG_GOT_COIN_CASE", True)
    for filler in fillers:
        sb3.give_item(filler, 1)
    sb3.coins(2000)
    sb3.position("CeladonCity_GameCorner_PrizeRoom", 2, 4)
    g3, work3 = _boot_builder(sb3)
    try:
        full_txt = _prize_clerk_redeem(g3, 2, ITEM_PRIZE_ROWS, 0, expect_success=False)
        require(
            ("bag is full" in full_txt.lower() or "no more room" in full_txt.lower())
            and g3.st()["coins"] == 2000
            and g3.bag_count("SMOKE_BALL") == 0,
            f"full ITEMS pocket must refuse SMOKE_BALL with 0 coin loss: {full_txt!r}, coins={g3.st()['coins']}",
        )
    finally:
        _close(g3, work3, "gc07")


@case(
    "gc08-prize-clerk-tms-exchange",
    "Prize Clerk 3 (TMs at `(6, 4)`): redeem `TM23` (-3500), `TM24` (-4000), `TM30` (-4500), `TM13` (-4000), and `TM35` (-4000) into `TM_CASE`",
)
def gc08_prize_clerk_tms_exchange():
    # 1. Redeem TM23 (IRON TAIL, 3500) + TM24 (THUNDERBOLT, 4000) from 9,999 coins -> 2,499, then verify short-coin refusal on TM30 (4500)
    sb1 = SaveBuilder()
    sb1.party_add("PIKACHU", 30)
    sb1.give_item("COIN_CASE", 1)
    sb1.flag("FLAG_GOT_COIN_CASE", True)
    sb1.coins(9999)
    sb1.position("CeladonCity_GameCorner_PrizeRoom", 6, 4)
    g1, work1 = _boot_builder(sb1)
    try:
        t23 = _prize_clerk_redeem(g1, 6, TM_PRIZE_ROWS, 1)
        require(
            "iron tail" in t23.lower()
            and g1.bag_count("TM_CASE") == 1
            and g1.bag_count("TM23") == 1
            and g1.st()["coins"] == 6499,
            f"TM23 redemption failed: txt={t23!r}, coins={g1.st()['coins']}, bag={g1.st()['bag']}",
        )

        t24 = _prize_clerk_redeem(g1, 6, TM_PRIZE_ROWS, 2)
        require(
            "thunderbolt" in t24.lower()
            and g1.bag_count("TM24") == 1
            and g1.st()["coins"] == 2499,
            f"TM24 redemption failed: txt={t24!r}, coins={g1.st()['coins']}",
        )

        short_tm30 = _prize_clerk_redeem(g1, 6, TM_PRIZE_ROWS, 3, expect_success=False)
        require(
            "shadow ball" in short_tm30.lower()
            and "need more coins" in short_tm30.lower()
            and g1.bag_count("TM30") == 0
            and g1.st()["coins"] == 2499,
            f"2499 coins must refuse TM30 (4500): {short_tm30!r}",
        )
    finally:
        _close(g1, work1)

    # 2. Redeem TM30 (SHADOW BALL, 4500) + TM13 (ICE BEAM, 4000, testing NO cancel first)
    sb2 = SaveBuilder()
    sb2.party_add("PIKACHU", 30)
    sb2.give_item("COIN_CASE", 1)
    sb2.flag("FLAG_GOT_COIN_CASE", True)
    sb2.coins(8500)
    sb2.position("CeladonCity_GameCorner_PrizeRoom", 6, 4)
    g2, work2 = _boot_builder(sb2)
    try:
        t30 = _prize_clerk_redeem(g2, 6, TM_PRIZE_ROWS, 3)
        require(
            "shadow ball" in t30.lower() and g2.bag_count("TM30") == 1 and g2.st()["coins"] == 4000,
            f"TM30 redemption failed: txt={t30!r}, coins={g2.st()['coins']}",
        )

        # Decline TM13 first -> keeps 4000 coins
        t13_no = _prize_clerk_redeem(g2, 6, TM_PRIZE_ROWS, 0, confirm=False)
        require("ice beam" in t13_no.lower() and g2.bag_count("TM13") == 0 and g2.st()["coins"] == 4000,
                f"declining TM13 changed state: {t13_no!r}")

        t13 = _prize_clerk_redeem(g2, 6, TM_PRIZE_ROWS, 0)
        require(
            "ice beam" in t13.lower() and g2.bag_count("TM13") == 1 and g2.st()["coins"] == 0,
            f"TM13 redemption failed: txt={t13!r}, coins={g2.st()['coins']}",
        )
    finally:
        _close(g2, work2)

    # 3. Redeem TM35 (FLAMETHROWER, 4000)
    sb3 = SaveBuilder()
    sb3.party_add("PIKACHU", 30)
    sb3.give_item("COIN_CASE", 1)
    sb3.flag("FLAG_GOT_COIN_CASE", True)
    sb3.coins(4000)
    sb3.position("CeladonCity_GameCorner_PrizeRoom", 6, 4)
    g3, work3 = _boot_builder(sb3)
    try:
        t35 = _prize_clerk_redeem(g3, 6, TM_PRIZE_ROWS, 4)
        require(
            "flamethrower" in t35.lower()
            and g3.bag_count("TM_CASE") == 1
            and g3.bag_count("TM35") == 1
            and g3.st()["coins"] == 0,
            f"TM35 redemption failed: txt={t35!r}, coins={g3.st()['coins']}",
        )
    finally:
        _close(g3, work3, "gc08")


@case(
    "gc09-prize-clerk-pokemon-party-join-abra-to-porygon",
    "Prize Clerk 2 (Pokémon at `(4, 4)`): redeem FireRed roster `ABRA` Lv9, `CLEFAIRY` Lv8, `DRATINI` Lv18, `SCYTHER` Lv25, and `PORYGON` Lv26 into party",
)
def gc09_prize_clerk_pokemon_party_join_abra_to_porygon():
    # 1. With 1 lead mon and 9,000 coins: PORYGON (9,999) refuses, then ABRA (180), CLEFAIRY (500), DRATINI (2800), SCYTHER (5500) join party
    sb1 = SaveBuilder()
    sb1.flag("FLAG_SYS_POKEDEX_GET", True)
    sb1.party_add("PIKACHU", 25)
    sb1.give_item("COIN_CASE", 1)
    sb1.flag("FLAG_GOT_COIN_CASE", True)
    sb1.coins(9000)
    sb1.position("CeladonCity_GameCorner_PrizeRoom", 4, 4)
    g1, work1 = _boot_builder(sb1)
    try:
        short_pory = _prize_clerk_redeem(g1, 4, MON_PRIZE_ROWS, 4, is_mon=True, expect_success=False)
        require(
            "need more coins" in short_pory.lower()
            and g1.st()["coins"] == 9000
            and len(g1.st()["party"]) == 1,
            f"9000 coins must refuse PORYGON (9999): {short_pory!r}",
        )

        expected_coins = 9000
        for row, sp_name, lv, price in (
            (0, "ABRA", 9, 180),
            (1, "CLEFAIRY", 8, 500),
            (2, "DRATINI", 18, 2800),
            (3, "SCYTHER", 25, 5500),
        ):
            expected_coins -= price
            txt = _prize_clerk_redeem(g1, 4, MON_PRIZE_ROWS, row, is_mon=True)
            st = g1.st()
            joined = st["party"][-1]
            require(
                f"obtained the {sp_name.lower()}" in txt.lower()
                and st["coins"] == expected_coins
                and joined["sp"] == sp_name
                and joined["lv"] == lv,
                f"prize mon {sp_name} mismatch: joined={joined}, coins={st['coins']} (want {expected_coins}), txt={txt!r}",
            )
            if sp_name == "ABRA":
                require("TELEPORT" in joined["moves"], f"Lv9 ABRA must know TELEPORT: {joined['moves']}")
        require(len(g1.st()["party"]) == 5 and g1.st()["coins"] == 20, f"unexpected party/coins: {g1.st()['party']}")
    finally:
        _close(g1, work1)

    # 2. Redeem PORYGON (Lv 26, 9,999 coins)
    sb2 = SaveBuilder()
    sb2.flag("FLAG_SYS_POKEDEX_GET", True)
    sb2.party_add("PIKACHU", 25)
    sb2.give_item("COIN_CASE", 1)
    sb2.flag("FLAG_GOT_COIN_CASE", True)
    sb2.coins(9999)
    sb2.position("CeladonCity_GameCorner_PrizeRoom", 4, 4)
    g2, work2 = _boot_builder(sb2)
    try:
        txt_pory = _prize_clerk_redeem(g2, 4, MON_PRIZE_ROWS, 4, is_mon=True)
        st2 = g2.st()
        pory = st2["party"][-1]
        require(
            "obtained the porygon" in txt_pory.lower()
            and st2["coins"] == 0
            and len(st2["party"]) == 2
            and pory["sp"] == "PORYGON"
            and pory["lv"] == 26,
            f"PORYGON Lv26 (9999) redemption failed: pory={pory}, coins={st2['coins']}, txt={txt_pory!r}",
        )
    finally:
        _close(g2, work2, "gc09")


@case(
    "gc10-prize-clerk-pokemon-full-party-pc-box-and-all-boxes-full",
    "Full 6-mon party sends redeemed `DRATINI` Lv18 to PC Box (+1 boxed & Dex caught); all `14x30` PC boxes full refuses with 0 coin loss",
)
def gc10_prize_clerk_pokemon_full_party_pc_box_and_all_boxes_full():
    # 1. 6 party mons + empty PC boxes -> DRATINI (Lv 18, 2800 coins) transfers to PC Box 1
    sb1 = SaveBuilder()
    sb1.flag("FLAG_SYS_POKEDEX_GET", True)
    for _ in range(6):
        sb1.party_add("PIKACHU", 20)
    sb1.give_item("COIN_CASE", 1)
    sb1.flag("FLAG_GOT_COIN_CASE", True)
    sb1.coins(3000)
    sb1.position("CeladonCity_GameCorner_PrizeRoom", 4, 4)
    g1, work1 = _boot_builder(sb1)
    try:
        st_before = g1.st()
        party_before = [(m["sp"], m["lv"], m["identity"]) for m in st_before["party"]]
        dex_caught_before = st_before["dex"][1]
        require(len(party_before) == 6 and sum(st_before["boxed"]) == 0, f"unexpected initial party/PC: {st_before}")

        txt_pc = _prize_clerk_redeem(g1, 4, MON_PRIZE_ROWS, 2, is_mon=True)
        st_after = g1.st()
        party_after = [(m["sp"], m["lv"], m["identity"]) for m in st_after["party"]]
        require(
            "obtained the dratini" in txt_pc.lower()
            and "transferred to" in txt_pc.lower()
            and st_after["coins"] == 200
            and party_after == party_before
            and sum(st_after["boxed"]) == 1
            and st_after["pc"][2] == 1
            and st_after["dex"][1] == dex_caught_before + 1,
            f"PC transfer failed: coins={st_after['coins']}, boxed={st_after['boxed']}, dex={st_after['dex']}, txt={txt_pc!r}",
        )
    finally:
        _close(g1, work1)

    # 2. 6 party mons AND all 14 x 30 (420) PC slots full -> clerk refuses without deducting coins
    sb2 = SaveBuilder()
    sb2.flag("FLAG_SYS_POKEDEX_GET", True)
    for _ in range(6):
        sb2.party_add("PIKACHU", 20)
    for box_i in range(14):
        for _ in range(30):
            sb2.pc_box_add(box_i, "RATTATA", 5)
    sb2.give_item("COIN_CASE", 1)
    sb2.flag("FLAG_GOT_COIN_CASE", True)
    sb2.coins(3000)
    sb2.position("CeladonCity_GameCorner_PrizeRoom", 4, 4)
    g2, work2 = _boot_builder(sb2)
    try:
        st0 = g2.st()
        require(len(st0["party"]) == 6 and sum(st0["boxed"]) == 420,
                f"expected 6 party + 420 boxed, got {len(st0['party'])} + {sum(st0['boxed'])}")

        txt_full = _prize_clerk_redeem(g2, 4, MON_PRIZE_ROWS, 2, is_mon=True, expect_success=False)
        st_end = g2.st()
        require(
            "no more room" in txt_full.lower()
            and st_end["coins"] == 3000
            and len(st_end["party"]) == 6
            and sum(st_end["boxed"]) == 420,
            f"full party + full 420 PC slots must refuse with 0 coin loss: coins={st_end['coins']}, txt={txt_full!r}",
        )
    finally:
        _close(g2, work2, "gc10")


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
    print(f"\nGAME_CORNER {passed}/{total} PASS in {time.monotonic() - t0:.1f}s", flush=True)
    return passed, failed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", action="store_true", help="List all Celadon Game Corner regression cases")
    ap.add_argument("--only", help="Comma-separated case IDs or short prefixes (e.g. gc01,gc04)")
    ap.add_argument("--artifacts", type=Path, help="Optional directory to capture evidence screenshots")
    args = ap.parse_args()

    if args.list:
        for cid, desc, _ in CASES:
            print(f"{cid:58s} {desc}")
        return 0

    ensure_binary()
    _, failed = run_selected(args.only, args.artifacts)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
