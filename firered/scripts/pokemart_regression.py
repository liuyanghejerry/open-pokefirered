#!/usr/bin/env python3
"""Dedicated Poké Mart & item-purchasing regression suite (`pm01`–`pm10`).

Verifies retail Pokémon FireRed (BPRE v1.0 / `pret/pokefirered`) shop semantics
across entry-menu clamping, insufficient-funds & mid-session depletion, quantity
D-Pad wrapping (`Up`/`Down`) vs clamping (`Left`/`Right`) & the 99-per-buy cap,
canceling at `"How many?"` (`B`) and `"Okay?"` (`NO` / `B`), 999 single-stack
refusal, 42-slot `ITEMS` pocket capacity vs existing-stack merge & cross-pocket
independence, TM Mart auto-granting `TM_CASE`, Viridian Parcel gate & Two Island
4-stage stall expansion, `SELL`-to-`BUY` funding & unsellable `price == 0` guard,
and non-standard counters (Celadon Rooftop Vending Machine & Cerulean Bike Shop).

Usage:
    python3 firered/scripts/pokemart_regression.py --list
    SDL_AUDIODRIVER=dummy python3 -B firered/scripts/pokemart_regression.py [--only pm01,pm05] [--artifacts DIR]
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
from sapphire_playthrough import scene  # noqa: E402
from save_builder import SaveBuilder  # noqa: E402
from trainer_tower_playthrough import save_with_menu  # noqa: E402

CASES = []
ARTIFACTS_DIR: Path | None = None


def case(cid: str, desc: str):
    def deco(fn):
        CASES.append((cid, desc, fn))
        return fn
    return deco


def _boot_builder(sb: SaveBuilder) -> tuple[Game, Path]:
    work = new_run_dir("frlg-pm-")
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


def open_mart(g: Game, *, stand=(4, 3), facing="left"):
    """Walk to a Poké Mart clerk and open the 3-row `BUY / SELL / SEE YA!` menu."""
    p.walk(g, stand[0], stand[1], tries=300)
    g.face(facing)
    g.tap("a", gap=2)
    texts: list[str] = []
    scene(g, texts, [], stop_when=lambda st: bool(st.get("shop")) and st["shop"].get("phase") == "Entry")
    shop = g.st().get("shop") or {}
    require(shop.get("phase") == "Entry", f"expected shop Entry phase, got: {shop}")
    return shop


def move_buy_cursor(g: Game, item: str) -> int:
    """Select `BUY` if needed and move the Buy list cursor onto `item`'s row."""
    g.shop_select(sell=False)
    stock = (g.st().get("shop") or {}).get("stock") or []
    require(item in stock, f"{item} is not sold in this mart: {stock}")
    target = stock.index(item)
    for _ in range(120):
        shop = g.st().get("shop") or {}
        if not shop.get("buy_ready", True):
            g.step(2)
            continue
        if shop["cursor"] == target:
            return target
        g.tap("down" if target > shop["cursor"] else "up", gap=3)
    raise AssertionError(f"failed to reach row {target} ({item}): {g.st().get('shop')}")


def wait_how_many_ready(g: Game) -> dict:
    """Wait until `BuyText::HowMany` finishes printing and the quantity prompt owns input."""
    for _ in range(240):
        shop = g.st().get("shop") or {}
        if shop.get("buy_text") is None and shop.get("prompt") and not shop["prompt"]["confirm"]:
            return shop["prompt"]
        g.step(2)
    raise AssertionError(f"quantity prompt never became ready: {g.st().get('shop')}")


def wait_confirm_ready(g: Game) -> dict:
    """Wait until `BuyText::Confirm` finishes printing and the `YES / NO` box owns input."""
    for _ in range(240):
        shop = g.st().get("shop") or {}
        if shop.get("buy_text") is None and shop.get("prompt") and shop["prompt"]["confirm"]:
            return shop["prompt"]
        g.step(2)
    raise AssertionError(f"purchase YES/NO confirm never became ready: {g.st().get('shop')}")


def attempt_buy_expect_refusal(g: Game, item: str, *, qty: int | None = None) -> str:
    """Attempt to buy `item` (either refused immediately for money when `qty is None`,
    or refused at `YES` confirmation for bag/stack capacity when `qty` is given),
    verify `BuyText::Refusal` fires, and return cleanly to the Buy list."""
    row = move_buy_cursor(g, item)
    g.tap("a", gap=2)
    if qty is None:
        seen_refusal = False
        msg = ""
        for _ in range(300):
            shop = g.st().get("shop") or {}
            require(shop.get("prompt") is None, f"insufficient money must not open HowMany prompt: {shop}")
            if shop.get("buy_text") == "Refusal":
                seen_refusal = True
                msg = shop.get("message") or msg
                printer = shop.get("buy_printer") or {}
                if printer.get("waiting_new_ab"):
                    g.tap("a", gap=2)
                else:
                    g.step(2)
                continue
            if seen_refusal and shop.get("buy_ready"):
                require(shop.get("cursor") == row, f"refusal must preserve cursor row {row}: {shop.get('cursor')}")
                return msg
            g.step(2)
        raise AssertionError(f"expected immediate money refusal for {item}, got: {g.st().get('shop')}")

    prompt = wait_how_many_ready(g)
    for _ in range(150):
        prompt = (g.st().get("shop") or {}).get("prompt") or {}
        if prompt.get("qty") == qty:
            break
        g.tap("up" if prompt["qty"] < qty else "down", gap=2)
    require(((g.st().get("shop") or {}).get("prompt") or {}).get("qty") == qty, f"failed to reach qty={qty}")
    g.tap("a", gap=2)
    wait_confirm_ready(g)
    g.tap("a", gap=2)  # confirm YES -> triggers BuyMenuTryMakePurchase -> Refusal
    seen_refusal = False
    msg = ""
    for _ in range(300):
        shop = g.st().get("shop") or {}
        if shop.get("buy_text") == "Refusal":
            seen_refusal = True
            msg = shop.get("message") or msg
            printer = shop.get("buy_printer") or {}
            if printer.get("waiting_new_ab"):
                g.tap("a", gap=2)
            else:
                g.step(2)
            continue
        if seen_refusal and shop.get("buy_ready"):
            require(shop.get("cursor") == row, f"capacity refusal must preserve cursor row {row}: {shop.get('cursor')}")
            return msg
        g.step(2)
    raise AssertionError(f"expected capacity refusal for {qty}x {item}, got: {g.st().get('shop')}")


@case("pm01-entry-menu-clamping-and-cancel", "Entry menu `BUY / SELL / SEE YA!` clamps at top/bottom without wrapping, resets to BUY on return, and exits cleanly")
def pm01_entry_menu_clamping_and_cancel():
    sb = SaveBuilder()
    sb.party_add("PIKACHU", 20)
    sb.money(3000)
    sb.position("CeruleanCity_Mart", 4, 3)
    g, work = _boot_builder(sb)
    try:
        shop = open_mart(g)
        require(shop["entry_cursor"] == 0, f"expected initial entry_cursor 0: {shop}")
        g.tap("up", gap=3)
        require(g.st()["shop"]["entry_cursor"] == 0, "Up at BUY (0) must NOT wrap to SEE YA! (2)")
        g.tap("down", gap=3)
        g.tap("down", gap=3)
        require(g.st()["shop"]["entry_cursor"] == 2, f"expected cursor 2: {g.st()['shop']['entry_cursor']}")
        g.tap("down", gap=3)
        require(g.st()["shop"]["entry_cursor"] == 2, "Down at SEE YA! (2) must NOT wrap to BUY (0)")

        # Enter BUY, then back out with B -> returns to Entry with cursor reset to 0 (BUY)
        g.shop_select(sell=False)
        g.tap("b", gap=3)
        for _ in range(300):
            sh = g.st().get("shop") or {}
            if sh.get("phase") == "Entry":
                break
            g.step(3)
        require((g.st().get("shop") or {}).get("entry_cursor") == 0, "return from BUY must reset entry_cursor to 0")

        # Exit via SEE YA! (Down, Down, A)
        g.tap("down", gap=3)
        g.tap("down", gap=3)
        g.tap("a", gap=3)
        scene(g, [], [])
        st = g.st()
        require(st["mode"] == "overworld" and st.get("shop") is None, f"SEE YA! must exit shop: {st.get('shop')}")
        require(st["money"] == 3000 and st.get("shop_uses") == 0,
                f"browsing without buying must keep money=3000 and shop_uses=0: {st}")
    finally:
        _close(g, work, "pm01")


@case("pm02-insufficient-money-and-mid-session-depletion", "Insufficient money (`¥199` and mid-session depletion to `¥100`) refuses before HowMany without charging")
def pm02_insufficient_money_and_mid_session_depletion():
    # 1. Starting with ¥199 (< ¥200 POKE_BALL)
    sb1 = SaveBuilder()
    sb1.party_add("PIKACHU", 20)
    sb1.money(199)
    sb1.position("CeruleanCity_Mart", 4, 3)
    g1, work1 = _boot_builder(sb1)
    try:
        open_mart(g1)
        msg = attempt_buy_expect_refusal(g1, "POKE_BALL", qty=None)
        require("money" in msg.lower(), f"expected not-enough-money refusal, got {msg!r}")
        g1.shop_close()
        require(g1.st()["money"] == 199 and g1.bag_count("POKE_BALL") == 0 and g1.st().get("shop_uses") == 0,
                f"refused purchase must not touch wallet/bag/stats: {g1.st()}")
    finally:
        g1.close()
        shutil.rmtree(work1, ignore_errors=True)

    # 2. Starting with ¥500: buy 2x POKE_BALL (-¥400 -> ¥100), then 3rd POKE_BALL in same session is refused
    sb2 = SaveBuilder()
    sb2.party_add("PIKACHU", 20)
    sb2.money(500)
    sb2.position("CeruleanCity_Mart", 4, 3)
    g2, work2 = _boot_builder(sb2)
    try:
        open_mart(g2)
        g2.shop_buy("POKE_BALL", 2)
        require(g2.st()["money"] == 100 and g2.bag_count("POKE_BALL") == 2 and g2.st().get("shop_uses") == 1,
                f"expected ¥100 and 2 balls after purchase: {g2.st()}")
        msg2 = attempt_buy_expect_refusal(g2, "POKE_BALL", qty=None)
        require("money" in msg2.lower(), f"mid-session depletion must trigger money refusal: {msg2!r}")
        g2.shop_close()
        require(g2.st()["money"] == 100 and g2.bag_count("POKE_BALL") == 2 and g2.st().get("shop_uses") == 1,
                f"post-depletion state mismatch: {g2.st()}")
    finally:
        _close(g2, work2, "pm02")


@case("pm03-quantity-bounds-wrap-clamp-and-exact-wallet", "Quantity D-Pad: Up/Down wrap around `min(money//price, 99)`, Left/Right clamp at `[1, 99]`, `max==1` locks, and no Premier Ball in BPRE")
def pm03_quantity_bounds_wrap_clamp_and_exact_wallet():
    # 1. Wallet-bounded ceiling (`¥1500 // ¥200 = 7`) + exact remainder + max==1 lock afterward
    sb1 = SaveBuilder()
    sb1.party_add("PIKACHU", 20)
    sb1.money(1500)
    sb1.position("CeruleanCity_Mart", 4, 3)
    g1, work1 = _boot_builder(sb1)
    try:
        open_mart(g1)
        move_buy_cursor(g1, "POKE_BALL")
        g1.tap("a", gap=2)
        pr = wait_how_many_ready(g1)
        require(pr["qty"] == 1 and pr["max"] == 7, f"expected qty=1, max=7 for ¥1500: {pr}")
        g1.tap("down", gap=3)
        require(g1.st()["shop"]["prompt"]["qty"] == 7, "Down from 1 must wrap to max=7")
        g1.tap("up", gap=3)
        require(g1.st()["shop"]["prompt"]["qty"] == 1, "Up from max=7 must wrap to 1")
        g1.tap("down", gap=3)  # back to 7 (¥1400)
        g1.tap("a", gap=2)
        wait_confirm_ready(g1)
        g1.tap("a", gap=2)
        for _ in range(200):
            if (g1.st().get("shop") or {}).get("await_ack"):
                g1.tap("a", gap=2)
                break
            g1.step(2)
        for _ in range(120):
            if (g1.st().get("shop") or {}).get("buy_ready"):
                break
            g1.step(2)
        require(g1.st()["money"] == 100 and g1.bag_count("POKE_BALL") == 7, "7x POKE_BALL must leave ¥100")

        # Remaining ¥100 affords exactly max=1 ANTIDOTE (¥100)
        move_buy_cursor(g1, "ANTIDOTE")
        g1.tap("a", gap=2)
        pr1 = wait_how_many_ready(g1)
        require(pr1["qty"] == 1 and pr1["max"] == 1, f"expected max=1 for ¥100 ANTIDOTE: {pr1}")
        for d in ("up", "down", "left", "right"):
            g1.tap(d, gap=3)
            require(g1.st()["shop"]["prompt"]["qty"] == 1, f"{d} must keep qty=1 when max==1")
        g1.tap("b", gap=3)
        g1.shop_close()
    finally:
        g1.close()
        shutil.rmtree(work1, ignore_errors=True)

    # 2. 99-per-transaction ceiling + Left/Right clamping + BPRE no-Premier-Ball rule
    sb2 = SaveBuilder()
    sb2.party_add("PIKACHU", 20)
    sb2.money(50000)
    sb2.position("CeruleanCity_Mart", 4, 3)
    g2, work2 = _boot_builder(sb2)
    try:
        open_mart(g2)
        move_buy_cursor(g2, "POKE_BALL")
        g2.tap("a", gap=2)
        pr2 = wait_how_many_ready(g2)
        require(pr2["qty"] == 1 and pr2["max"] == 99, f"expected max=99 cap on rich wallet: {pr2}")
        g2.tap("left", gap=3)
        require(g2.st()["shop"]["prompt"]["qty"] == 1, "Left at 1 must clamp at 1, not wrap")
        for _ in range(11):
            g2.tap("right", gap=3)
        require(g2.st()["shop"]["prompt"]["qty"] == 99, "Right +10 must clamp at 99, not wrap")
        g2.tap("a", gap=2)
        wait_confirm_ready(g2)
        g2.tap("a", gap=2)
        g2.shop_close()
        require(g2.bag_count("POKE_BALL") == 99 and g2.st()["money"] == 30200,
                f"expected 99 POKE_BALL and ¥30200: bag={g2.st()['bag']}, money={g2.st()['money']}")
        require(g2.bag_count("PREMIER_BALL") == 0,
                "FireRed BPRE v1.0 must NOT award R/S/E Premier Ball when buying >=10 Poké Balls")
    finally:
        _close(g2, work2, "pm03")


@case("pm04-cancel-at-quantity-and-confirm-no-or-b", "Canceling at HowMany (`B`) or Confirm (`NO` / `B`) preserves cursor row, wallet, bag, and SHOPPED=0")
def pm04_cancel_at_quantity_and_confirm_no_or_b():
    sb = SaveBuilder()
    sb.party_add("PIKACHU", 20)
    sb.money(5000)
    sb.position("CeruleanCity_Mart", 4, 3)
    g, work = _boot_builder(sb)
    try:
        open_mart(g)
        row = move_buy_cursor(g, "SUPER_POTION")

        # 1. Cancel at HowMany with B
        g.tap("a", gap=2)
        wait_how_many_ready(g)
        g.tap("up", gap=3)
        g.tap("up", gap=3)
        require(g.st()["shop"]["prompt"]["qty"] == 3, "expected qty=3 before B cancel")
        g.tap("b", gap=3)
        for _ in range(60):
            if g.st()["shop"].get("buy_ready"):
                break
            g.step(2)
        require(g.st()["shop"]["cursor"] == row and g.st()["money"] == 5000 and g.bag_count("SUPER_POTION") == 0,
                "B at HowMany must cancel cleanly")

        # 2. Cancel at Confirm YES/NO by selecting NO (Down + A)
        g.tap("a", gap=2)
        wait_how_many_ready(g)
        g.tap("up", gap=3)
        g.tap("a", gap=2)
        wait_confirm_ready(g)
        g.tap("down", gap=3)
        require(g.st()["shop"]["prompt"]["yes"] is False, "Down on confirm must highlight NO")
        g.tap("a", gap=3)
        for _ in range(60):
            if g.st()["shop"].get("buy_ready"):
                break
            g.step(2)
        require(g.st()["shop"]["cursor"] == row and g.st()["money"] == 5000 and g.bag_count("SUPER_POTION") == 0,
                "NO at Confirm must cancel cleanly")

        # 3. Cancel at Confirm YES/NO by pressing B
        g.tap("a", gap=2)
        wait_how_many_ready(g)
        g.tap("a", gap=2)
        wait_confirm_ready(g)
        g.tap("b", gap=3)
        for _ in range(60):
            if g.st()["shop"].get("buy_ready"):
                break
            g.step(2)
        g.shop_close()
        require(g.st()["money"] == 5000 and g.bag_count("SUPER_POTION") == 0 and g.st().get("shop_uses") == 0,
                f"all three cancel paths must keep wallet=5000 and shop_uses=0: {g.st()}")
    finally:
        _close(g, work, "pm04")


@case("pm05-stack-cap-999-boundary", "Single-stack 999 cap: holding 995 POKE_BALL refuses +5, accepts +4 -> 999, then refuses +1")
def pm05_stack_cap_999_boundary():
    sb = SaveBuilder()
    sb.party_add("PIKACHU", 20)
    sb.money(20000)
    sb.give_item("POKE_BALL", 995)
    sb.position("CeruleanCity_Mart", 4, 3)
    g, work = _boot_builder(sb)
    try:
        open_mart(g)
        msg1 = attempt_buy_expect_refusal(g, "POKE_BALL", qty=5)
        require("no more room" in msg1.lower(), f"995 + 5 must fail with no-more-room: {msg1!r}")
        require(g.bag_count("POKE_BALL") == 995 and g.st()["money"] == 20000 and g.st().get("shop_uses") == 0,
                "995 + 5 refusal must not charge or increment shop_uses")

        g.shop_buy("POKE_BALL", 4)
        require(g.bag_count("POKE_BALL") == 999 and g.st()["money"] == 19200 and g.st().get("shop_uses") == 1,
                f"995 + 4 must hit exact 999 cap: {g.st()}")

        msg2 = attempt_buy_expect_refusal(g, "POKE_BALL", qty=1)
        require("no more room" in msg2.lower(), f"999 + 1 must fail single-stack cap: {msg2!r}")
        g.shop_close()
        require(g.bag_count("POKE_BALL") == 999 and g.st()["money"] == 19200 and g.st().get("shop_uses") == 1,
                "post-999 refusal must preserve exact 999 stack and ¥19200")
    finally:
        _close(g, work, "pm05")


@case("pm06-pocket-slot-capacity-full-vs-existing-stack", "Full 42-slot ITEMS pocket refuses new SUPER_POTION, merges into existing ANTIDOTE stack, and still buys POKE_BALL")
def pm06_pocket_slot_capacity_full_vs_existing_stack():
    items_db = json.loads((ROOT / "assets" / "items.json").read_text())
    candidates = [
        r["name"]
        for r in items_db
        if r.get("pocket") == "ITEMS"
        and not r.get("studio_retired", False)
        and r.get("price", 0) > 0
        and r["name"] != "SUPER_POTION"
        and not r["name"].startswith("ITEM_0")
    ]
    require("ANTIDOTE" in candidates and len(candidates) >= 42, f"not enough ITEMS candidates: {len(candidates)}")
    chosen = ["ANTIDOTE"] + [n for n in candidates if n != "ANTIDOTE"][:41]
    require(len(chosen) == 42, f"expected 42 distinct ITEMS-pocket items, got {len(chosen)}")

    sb = SaveBuilder()
    sb.party_add("PIKACHU", 20)
    sb.money(20000)
    for name in chosen:
        sb.give_item(name, 2 if name == "ANTIDOTE" else 1)
    sb.position("CeruleanCity_Mart", 4, 3)
    g, work = _boot_builder(sb)
    try:
        open_mart(g)
        # 1. New ITEMS-pocket item (`SUPER_POTION`) refused because all 42 ITEMS slots are occupied
        msg = attempt_buy_expect_refusal(g, "SUPER_POTION", qty=1)
        require("no more room" in msg.lower(), f"43rd ITEMS slot must be refused: {msg!r}")
        require(g.bag_count("SUPER_POTION") == 0 and g.st()["money"] == 20000,
                "refused 43rd slot must not charge money")

        # 2. Existing ITEMS-pocket stack (`ANTIDOTE`) merges cleanly (`2 -> 5`, -¥300)
        g.shop_buy("ANTIDOTE", 3)
        require(g.bag_count("ANTIDOTE") == 5 and g.st()["money"] == 19700,
                f"existing stack merge failed: {g.bag_count('ANTIDOTE')} {g.st()['money']}")

        # 3. Separate pocket (`POKE_BALLS`) still has 13 empty slots (`0 -> 2`, -¥400)
        g.shop_buy("POKE_BALL", 2)
        g.shop_close()
        require(g.bag_count("POKE_BALL") == 2 and g.st()["money"] == 19300 and g.st().get("shop_uses") == 2,
                f"POKE_BALLS pocket must remain purchasable when ITEMS is full: {g.st()}")
    finally:
        _close(g, work, "pm06")


@case("pm07-tm-mart-auto-tm-case-and-layout", "Celadon 2F TM Mart (`tm_mart=True`) auto-grants TM_CASE when absent and stacks repeat TM purchases")
def pm07_tm_mart_auto_tm_case_and_layout():
    sb = SaveBuilder()
    sb.data["bag"]["slots"] = []
    sb.party_add("PIKACHU", 25)
    sb.money(20000)
    sb.position("CeladonCity_DepartmentStore_2F", 3, 6)
    g, work = _boot_builder(sb)
    try:
        require(g.bag_count("TM_CASE") == 0 and g.bag_count("TM31") == 0, "must start without TM_CASE or TM31")
        open_mart(g, stand=(3, 6), facing="left")
        g.shop_select(sell=False)
        require(g.st()["shop"].get("tm_mart") is True, f"Celadon 2F TM clerk must use tm_mart=True: {g.st()['shop']}")
        g.shop_buy("TM31", 1)
        require(g.bag_count("TM_CASE") == 1 and g.bag_count("TM31") == 1 and g.st()["money"] == 17000,
                f"buying first TM must auto-insert TM_CASE x1: {g.st()['bag']}")
        g.shop_buy("TM31", 2)
        g.shop_close()
        require(g.bag_count("TM_CASE") == 1 and g.bag_count("TM31") == 3 and g.st()["money"] == 11000,
                f"repeat TM purchase must stack without duplicating TM_CASE: {g.st()['bag']}")
        require(g.st().get("shop_uses") == 2, f"expected shop_uses == 2: {g.st().get('shop_uses')}")
    finally:
        _close(g, work, "pm07")


@case("pm08-viridian-parcel-gate-and-two-island-expansion", "Viridian Mart Oak's Parcel gate vs normal stock & Two Island stall 2-item -> 8-item post-Sapphire expansion")
def pm08_viridian_parcel_gate_and_two_island_expansion():
    # 1a. Viridian Mart before delivering Oak's Parcel (`VAR_MAP_SCENE_VIRIDIAN_CITY_MART == 0 -> 1`)
    sb1 = SaveBuilder()
    sb1.party_add("CHARMANDER", 5)
    sb1.var("VAR_MAP_SCENE_VIRIDIAN_CITY_MART", 0)
    sb1.position("ViridianCity", 36, 20)
    g1, work1 = _boot_builder(sb1)
    try:
        p.enter_warp(g1, (36, 19), "up", expect_map="ViridianCity_Mart")
        for _ in range(400):
            st = g1.st()
            if g1.bag_count("OAKS_PARCEL") == 1 and st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
                break
            if st["mode"] == "dialog":
                g1.interact()
            elif not p.clear_prompts(g1):
                g1.step(4)
        require(g1.bag_count("OAKS_PARCEL") == 1 and g1.st().get("shop") is None,
                f"Viridian Mart must hand over OAKS_PARCEL before functioning as a shop: {g1.st()['bag']}")
        # While VAR_MAP_SCENE_VIRIDIAN_CITY_MART == 1, talking to clerk says hi to Oak instead of opening shop
        p.walk(g1, 4, 3, tries=120)
        g1.face("left")
        g1.tap("a", gap=2)
        hi_texts = []
        scene(g1, hi_texts, [])
        require("oak" in " ".join(hi_texts).lower() and g1.st().get("shop") is None,
                f"clerk must remind about Oak before parcel delivery: {hi_texts}")
    finally:
        g1.close()
        shutil.rmtree(work1, ignore_errors=True)

    # 1b. Viridian Mart after parcel delivered (`VAR_MAP_SCENE_VIRIDIAN_CITY_MART == 2`) opens normal shop
    sb1b = SaveBuilder()
    sb1b.party_add("CHARMANDER", 8)
    sb1b.var("VAR_MAP_SCENE_VIRIDIAN_CITY_MART", 2)
    sb1b.money(1000)
    sb1b.position("ViridianCity_Mart", 4, 3)
    g1b, work1b = _boot_builder(sb1b)
    try:
        open_mart(g1b)
        g1b.shop_select(sell=False)
        require(g1b.st()["shop"]["stock"] == ["POKE_BALL", "POTION", "ANTIDOTE", "PARALYZE_HEAL"],
                f"unexpected Viridian Mart stock: {g1b.st()['shop']['stock']}")
        g1b.shop_close()
    finally:
        g1b.close()
        shutil.rmtree(work1b, ignore_errors=True)

    # 1b. Two Island stall Initial (2 items) vs Expanded3 post-Sapphire (8 items)
    sb2 = SaveBuilder()
    sb2.party_add("PIKACHU", 30)
    sb2.money(10000)
    sb2.position("TwoIsland", 28, 5)
    g2, work2 = _boot_builder(sb2)
    try:
        open_mart(g2, stand=(28, 5), facing="up")
        g2.shop_select(sell=False)
        initial_stock = g2.st()["shop"]["stock"]
        require(initial_stock == ["GREAT_BALL", "FRESH_WATER"],
                f"Two Island Initial stock must be ['GREAT_BALL', 'FRESH_WATER'], got {initial_stock}")
        g2.shop_close()
    finally:
        g2.close()
        shutil.rmtree(work2, ignore_errors=True)

    sb3 = SaveBuilder().postgame(sapphire_done=True)
    sb3.money(15000)
    for flg in ("FLAG_RESCUED_LOSTELLE", "FLAG_TWO_ISLAND_SHOP_INTRODUCED",
                "FLAG_TWO_ISLAND_SHOP_EXPANDED_1", "FLAG_TWO_ISLAND_SHOP_EXPANDED_2"):
        sb3.flag(flg, True)
    sb3.position("TwoIsland_PokemonCenter_1F", 7, 6)
    g3, work3 = _boot_builder(sb3)
    try:
        p.leave_center(g3)  # triggers TwoIsland_OnTransition -> SetShopExpanded3
        open_mart(g3, stand=(28, 5), facing="up")
        g3.shop_select(sell=False)
        exp3_stock = g3.st()["shop"]["stock"]
        expected_exp3 = [
            "ULTRA_BALL", "REPEAT_BALL", "TIMER_BALL", "LEMONADE",
            "SODA_POP", "FRESH_WATER", "MOOMOO_MILK", "LAVA_COOKIE",
        ]
        require(exp3_stock == expected_exp3,
                f"expected 8-item Two Island Expanded3 stock {expected_exp3}, got {exp3_stock}")
        g3.shop_buy("LAVA_COOKIE", 2)
        g3.shop_buy("TIMER_BALL", 1)
        g3.shop_close()
        require(g3.bag_count("LAVA_COOKIE") == 2 and g3.bag_count("TIMER_BALL") == 1,
                f"failed to buy Expanded3 items: {g3.st()['bag']}")
    finally:
        _close(g3, work3, "pm08")


@case("pm09-sell-to-fund-buy-and-unsellable-guard", "Refuses unsellable Key Item (`BICYCLE`), sells `NUGGET` + `ANTIDOTE` at half price to fund `SUPER_POTION`, and persists via SAVE")
def pm09_sell_to_fund_buy_and_unsellable_guard():
    sb = SaveBuilder().postgame()
    sb.data["bag"]["slots"] = [["NUGGET", 1], ["ANTIDOTE", 4], ["BICYCLE", 1]]
    sb.money(100)
    sb.position("CeruleanCity_Mart", 4, 3)
    g, work = _boot_builder(sb)
    try:
        open_mart(g)
        # 1. Cannot afford SUPER_POTION (¥700) on ¥100
        attempt_buy_expect_refusal(g, "SUPER_POTION", qty=None)
        g.tap("b", gap=3)
        for _ in range(300):
            if (g.st().get("shop") or {}).get("phase") == "Entry":
                break
            g.step(3)

        # 2. Enter SELL -> switch to Key Items pocket (pocket 1) -> try selling BICYCLE (price==0) -> Reject
        g.shop_select(sell=True)
        for _ in range(80):
            inv = (g.st().get("shop") or {}).get("inventory") or {}
            if inv.get("ready") and inv["resources"]["bag_pocket"] == 1:
                break
            if inv.get("ready"):
                g.tap("right", gap=4)
            else:
                g.step(3)
        g.tap("a", gap=3)  # select BICYCLE -> Reject ("Oh, no. I can't buy that.")
        rejected = False
        for _ in range(240):
            sh = g.st().get("shop") or {}
            if sh.get("sell_text") == "Reject":
                rejected = True
                pr = sh.get("sell_printer") or {}
                if pr.get("waiting_new_ab"):
                    g.tap("a", gap=2)
                else:
                    g.step(2)
                continue
            if rejected and sh.get("sell_text") is None and (sh.get("inventory") or {}).get("ready"):
                break
            g.step(2)
        require(rejected and g.bag_count("BICYCLE") == 1 and g.st()["money"] == 100,
                "unsellable BICYCLE must be rejected without removing item or paying money")

        # 3. Sell 1x NUGGET (+¥5000) and 2x ANTIDOTE (+¥100) -> wallet = ¥5200
        g.shop_sell("NUGGET", 1)
        g.shop_sell("ANTIDOTE", 2)
        require(g.st()["money"] == 5200 and g.bag_count("NUGGET") == 0 and g.bag_count("ANTIDOTE") == 2,
                f"expected ¥5200 after selling Nugget & 2 Antidotes: {g.st()}")

        # 4. Switch back to BUY and purchase 7x SUPER_POTION (-¥4900 -> ¥300), then SAVE & cold reload
        g.shop_buy("SUPER_POTION", 7)
        g.shop_close()
        save_with_menu(g)
        g.close()

        g = Game(save_path=work / "save.json", cwd=work, automatic_repels=False)
        g.wait("control_ready", 400)
        require(
            g.st()["money"] == 300
            and g.bag_count("SUPER_POTION") == 7
            and g.bag_count("ANTIDOTE") == 2
            and g.bag_count("NUGGET") == 0
            and g.bag_count("BICYCLE") == 1,
            f"sell-to-buy transaction did not persist across reload: money={g.st()['money']} bag={g.st()['bag']}",
        )
    finally:
        _close(g, work, "pm09")


@case("pm10-non-standard-purchase-counters-vending-and-bikeshop", "Celadon Rooftop Vending Machine (4-row wrap, drink loop, short-wallet exit, SHOPPED=0) & Cerulean Bike Shop ¥1,000,000 guard")
def pm10_non_standard_purchase_counters_vending_and_bikeshop():
    # 1. Celadon Rooftop Vending Machine
    sb1 = SaveBuilder()
    sb1.party_add("PIKACHU", 25)
    sb1.money(850)
    sb1.position("CeladonCity_DepartmentStore_Roof", 10, 4)
    g1, work1 = _boot_builder(sb1)
    try:
        g1.face("up")
        g1.tap("a", gap=2)
        scene(g1, [], [], stop_when=lambda st: bool(st.get("mchoice")))
        mc0 = g1.st()["mchoice"]
        mc_labels = mc0.get("items") if isinstance(mc0.get("items"), list) else mc0.get("rows")
        require(mc_labels == ["FRESH WATER", "SODA POP", "LEMONADE", "EXIT"],
                f"unexpected vending rows: {mc0}")
        # 4-row multichoice wraps (`count > 3`)
        g1.tap("up", gap=3)
        require(g1.st()["mchoice"]["cursor"] == 3, f"Up from 0 on 4-row vending list must wrap to 3: {g1.st()['mchoice']}")
        g1.tap("down", gap=3)
        require(g1.st()["mchoice"]["cursor"] == 0, f"Down from 3 on 4-row vending list must wrap to 0: {g1.st()['mchoice']}")

        # Buy LEMONADE (row 2, -¥350 -> ¥500)
        g1.tap("down", gap=3)
        g1.tap("down", gap=3)
        g1.tap("a", gap=3)
        scene(g1, [], [], stop_when=lambda st: bool(st.get("mchoice")))
        require(g1.st()["mchoice"]["cursor"] == 0 and g1.st()["money"] == 500 and g1.bag_count("LEMONADE") == 1,
                f"ChooseNewDrink must reset cursor to 0 after LEMONADE: {g1.st()}")

        # Buy SODA_POP (row 1, -¥300 -> ¥200)
        g1.tap("down", gap=3)
        g1.tap("a", gap=3)
        scene(g1, [], [], stop_when=lambda st: bool(st.get("mchoice")))
        require(g1.st()["money"] == 200 and g1.bag_count("SODA_POP") == 1, "expected ¥200 after SODA_POP")

        # Try SODA_POP again with ¥200 (< ¥300) -> "Oops, not enough money!" and exits machine
        g1.tap("down", gap=3)
        g1.tap("a", gap=3)
        vtexts = []
        scene(g1, vtexts, [])
        require("not enough money" in " ".join(vtexts).lower(), f"expected vending short-wallet line: {vtexts}")
        require(g1.st()["money"] == 200 and g1.st().get("shop_uses") == 0,
                "vending machine must not deduct on refusal or increment GAME_STAT_SHOPPED")
    finally:
        g1.close()
        shutil.rmtree(work1, ignore_errors=True)

    # 2. Cerulean Bike Shop without BIKE_VOUCHER at max wallet ¥999,999
    sb2 = SaveBuilder()
    sb2.party_add("PIKACHU", 25)
    sb2.money(999999)
    sb2.position("CeruleanCity_BikeShop", 8, 3)
    g2, work2 = _boot_builder(sb2)
    try:
        # Clerk is at (9,3); approach from reachable neighbor
        for sx, sy, fdir in ((8, 3, "right"), (7, 3, "right"), (9, 5, "up"), (9, 4, "up")):
            if p.reachable(g2, (sx, sy), npcs=True):
                p.walk(g2, sx, sy, tries=120)
                g2.face(fdir)
                break
        g2.tap("a", gap=2)
        scene(g2, [], [], stop_when=lambda st: bool(st.get("mchoice")))
        g2.tap("a", gap=3)  # row 0: BICYCLE ¥1,000,000
        btexts = []
        scene(g2, btexts, [])
        require("afford" in " ".join(btexts).lower(), f"Bike Shop must refuse ¥1,000,000 purchase: {btexts}")
        require(g2.st()["money"] == 999999 and g2.bag_count("BICYCLE") == 0,
                "Bike Shop refusal must keep ¥999,999 untouched")
    finally:
        _close(g2, work2, "pm10")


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
    print(f"\nPOKEMART {passed}/{total} PASS in {time.monotonic() - t0:.1f}s", flush=True)
    return passed, failed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", action="store_true", help="List all Poké Mart regression cases")
    ap.add_argument("--only", help="Comma-separated case IDs or short prefixes (e.g. pm01,pm05)")
    ap.add_argument("--artifacts", type=Path, help="Optional directory to capture evidence screenshots")
    args = ap.parse_args()

    if args.list:
        for cid, desc, _ in CASES:
            print(f"{cid:52s} {desc}")
        return 0

    _, failed = run_selected(args.only, args.artifacts)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
