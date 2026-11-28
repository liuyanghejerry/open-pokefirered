#!/usr/bin/env python3
"""Dedicated FireRed (US BPRE v1.0) Safari Zone Regression Suite (`sz01`–`sz10`).

Verifies end-to-end controller-driven Safari Zone mechanics, battles, exploration,
and key-item quests against `pret/pokefirered` (`src/safari_zone.c`,
`src/battle_controller_safari.c`, `src/battle_script_commands.c`,
`data/scripts/safari_zone.inc`, `data/maps/FuchsiaCity_SafariZone_Entrance/scripts.inc`,
`data/maps/SafariZone_SecretHouse/scripts.inc`,
`data/maps/FuchsiaCity_WardensHouse/scripts.inc`):
- `sz01`: Entrance gate (`(4, 3)`) `¥500` ticket flow — `< ¥500` (`499`) refusal,
          `NO` (`B`) refusal, full PC (`6` party + `14 x 30` boxes) refusal without
          deducting `¥500`, and `YES` entry (`600` steps, `30` `SAFARI_BALL`s).
- `sz02`: `START -> RETIRE` (`NO` stays vs `YES` exits & strips `SAFARI_BALL`s) and
          South Gate `(26, 30)` early-exit prompt (`NO` returns vs `YES` exits).
- `sz03`: `600`-step timer countdown to `0` on non-grass floor triggering PA
          `"Ding-dong! Time's up!"` and automatic warp-out to Entrance.
- `sz04`: Safari `2x2` battle menu (`BALL`/`BAIT`/`ROCK`/`RUN`) cursor clamping and
          100% guaranteed `RUN` escape regardless of party speed.
- `sz05`: Safari battle `BAIT` (`"threw some BAIT"` / `"eating"`, catch factor
          halved) and `ROCK` (`"threw a ROCK"` / `"angry"`, catch & flee factors
          doubled) without consuming `SAFARI_BALL`s.
- `sz06`: `SAFARI_BALL` capture into non-full party (`pokeball == 5`) and full-party
          (`6/6`) automatic transfer into PC Box 1.
- `sz07`: `0`-Safari-Ball mid-battle exhaustion (`"ANNOUNCER: You're out of
          SAFARI BALLS! Game over!"`) and `ExitWalkIn` warp-out to Entrance `(4, 4)`.
- `sz08`: Full multi-area Safari navigation (`Center -> East -> North -> West` with
          `MAX_REPEL` & elevation-aware pathing) and `GOLD_TEETH` pickup at `(28, 14)`.
- `sz09`: `SafariZone_SecretHouse` entry from `SafariZone_West`, `HM03` (`SURF`)
          campaign prize from attendant (`FLAG_GOT_HM03`), and repeat-talk idempotency.
- `sz10`: `FuchsiaCity_WardensHouse` Warden mumbled speech before `GOLD_TEETH`,
          `GOLD_TEETH -> HM04` (`STRENGTH`) handover (`FLAG_GOT_HM04`), teaching &
          using `STRENGTH`, pushing the `(11, 6)` boulder, and collecting `RARE_CANDY`.

Usage:
    python3 scripts/safari_zone_regression.py --list
    python3 scripts/safari_zone_regression.py [--only sz01,sz05] [--artifacts DIR]
"""

import argparse
import json
import shutil
import sys
import time
from collections.abc import Callable
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))

from field_text_snapshot import decode_field_text  # noqa: E402
from frlg import Game, ensure_binary, new_run_dir, pocket_of, require  # noqa: E402
import playthrough_frlg as p  # noqa: E402
from save_builder import SaveBuilder  # noqa: E402

CASES: list[tuple[str, str, Callable[[], None]]] = []
ARTIFACTS_DIR: Path | None = None

SAFARI_BALL_ID = 5  # ITEM_SAFARI_BALL in assets/items.json


def case(cid: str, desc: str):
    def deco(fn: Callable[[], None]):
        CASES.append((cid, desc, fn))
        return fn
    return deco


def _boot_builder(
    sb: SaveBuilder,
    *,
    prefix: str = "frlg-sz-",
    automatic_repels: bool = False,
) -> tuple[Game, Path]:
    work = new_run_dir(prefix)
    sav = work / "save.json"
    sb.write(sav)
    g = Game(save_path=sav, cwd=work, automatic_repels=automatic_repels)
    g.wait("control_ready", 400)
    return g, work


def _close(g: Game | None, work: Path, cid: str | None = None):
    try:
        if g is not None:
            if cid and ARTIFACTS_DIR is not None:
                ARTIFACTS_DIR.mkdir(parents=True, exist_ok=True)
                g.cmd(cmd="capture_frame", path=str((ARTIFACTS_DIR / f"{cid}.png").resolve()))
            g.close()
            for rdir in getattr(g, "previous_run_dirs", []) + ([g.run_dir] if g.run_dir else []):
                shutil.rmtree(rdir, ignore_errors=True)
    finally:
        shutil.rmtree(work, ignore_errors=True)


def _record_field_text(st: dict, seen: list[str]):
    owner = st.get("native_field_message") or {}
    pr = owner.get("printer") or {}
    if pr.get("raw") is not None:
        txt = " ".join(decode_field_text(pr["raw"]).replace("\u2019", "'").replace("\u2018", "'").split())
        if txt and (not seen or seen[-1] != txt):
            seen.append(txt)
    if st.get("dtext"):
        txt = " ".join(" ".join(st["dtext"]).replace("\u2019", "'").replace("\u2018", "'").split())
        if txt and (not seen or seen[-1] != txt):
            seen.append(txt)


def _yesno_cursor(st: dict) -> int | None:
    choice = (st.get("field_interaction") or {}).get("yes_no") or {}
    window = (st.get("native_field_message") or {}).get("yes_no") or {}
    if choice.get("input_ready") and window.get("visible_shown"):
        return int(window["cursor"])
    if st.get("dchoice_live"):
        return int(st.get("dchoice_cursor") or 0)
    return None


def _wait_yesno(g: Game, label: str, *, tries: int = 360) -> tuple[dict, list[str]]:
    """Advance dialogue pages with A until a field YES/NO prompt is ready for input."""
    texts: list[str] = []
    for _ in range(tries):
        st = g.st()
        _record_field_text(st, texts)
        if _yesno_cursor(st) is not None:
            return st, texts
        owner = st.get("native_field_message") or {}
        pr = owner.get("printer") or {}
        inter = st.get("field_interaction") or {}
        if pr.get("waiting_new_ab") or inter.get("terminal_button") or st["mode"] == "dialog":
            g.tap("a", gap=3)
        else:
            g.step(6)
    raise AssertionError(f"{label}: YES/NO prompt never became ready at {g.pos()} ({texts})")


def _answer_yesno(g: Game, yes: bool, *, use_b_for_no: bool = True):
    """Answer an active field YES/NO prompt with A (YES) or B / DOWN+A (NO)."""
    for _ in range(30):
        st = g.st()
        cur = _yesno_cursor(st)
        if cur is None:
            return
        if yes:
            if cur != 0:
                g.tap("up", gap=2)
                continue
            g.tap("a", gap=3)
            return
        if use_b_for_no:
            g.tap("b", gap=3)
            return
        if cur != 1:
            g.tap("down", gap=2)
            continue
        g.tap("a", gap=3)
        return
    raise AssertionError("YES/NO prompt remained open after answer")


def _settle_field_scene(
    g: Game,
    done: Callable[[dict], bool],
    label: str,
    *,
    tries: int = 500,
) -> list[str]:
    """Page out dialogue boxes and scripted movements until `done(st)` holds."""
    texts: list[str] = []
    for _ in range(tries):
        st = g.st()
        _record_field_text(st, texts)
        if done(st):
            return texts
        owner = st.get("native_field_message") or {}
        pr = owner.get("printer") or {}
        inter = st.get("field_interaction") or {}
        if pr.get("waiting_new_ab") or inter.get("terminal_button") or st["mode"] == "dialog":
            g.tap("a", gap=3)
        else:
            g.step(6)
    raise AssertionError(f"{label}: scene did not finish at {g.pos()}, mode={g.st().get('mode')}, texts={texts}")


def _enter_safari_from_gate(g: Game) -> list[str]:
    """From `FuchsiaCity_SafariZone_Entrance (4, 4)`, step UP onto `(4, 3)`, pay ¥500,
    and arrive at `SafariZone_Center (26, 30)` with `safari == [1, 600]` & `30` balls."""
    st0 = g.st()
    require(st0["map"] == "FuchsiaCity_SafariZone_Entrance", f"expected Safari Entrance, got {g.pos()}")
    if (st0["x"], st0["y"]) != (4, 4):
        g.nav_to(4, 4, tries=60)
    money_before = g.st()["money"]
    g.face("up")
    g.d.press("up")
    g.step(18)
    _, ask_texts = _wait_yesno(g, "Safari ¥500 gate ask")
    _answer_yesno(g, True)
    post_texts = _settle_field_scene(
        g,
        lambda s: (
            s["map"] == "SafariZone_Center"
            and s["mode"] == "overworld"
            and not s.get("script")
            and not s.get("locked")
            and s["safari"][0] == 1
        ),
        "Safari gate entry into SafariZone_Center",
    )
    st = g.st()
    require(g.pos() == ("SafariZone_Center", 26, 30), f"expected Center (26, 30), got {g.pos()}")
    require(st["safari"] == [1, 600], f"expected safari [1, 600], got {st['safari']}")
    require(g.bag_count("SAFARI_BALL") == 30, f"expected 30 SAFARI_BALL, got {g.bag_count('SAFARI_BALL')}")
    require(st["money"] == money_before - 500, f"expected money {money_before - 500}, got {st['money']}")
    return ask_texts + post_texts


def _close_to_overworld(g: Game, *, tries: int = 240):
    """Close any open FieldBag / StartMenu back to unlocked overworld."""
    for _ in range(tries):
        st = g.st()
        host = st.get("native_party_bag_parent") or {}
        if st["mode"] == "overworld" and not st.get("menu") and not host and not st.get("locked"):
            return st
        if st["mode"] == "dialog":
            g.tap("a", gap=3)
            continue
        field = host.get("field_bag") or {}
        if host.get("task") in ("BagWaitMessage", "PouchWaitMessage") or field.get("panel") in ("Message", "Receipt"):
            g.tap("a", gap=3)
            continue
        g.tap("b", gap=4)
    raise AssertionError(f"failed to close menus to overworld: {g.st()}")


def _toss_bag_item(g: Game, item: str, qty: int):
    """Toss `qty` of `item` via real `START -> BAG -> TOSS` menu inputs."""
    before = g.bag_count(item)
    require(1 <= qty <= before, f"cannot toss {qty} of {item} (have {before})")

    # 1. Open FieldBag
    for _ in range(180):
        st = g.st()
        host = st.get("native_party_bag_parent") or {}
        field = host.get("field_bag") or {}
        if field.get("stage") == "Active" and host.get("callback") == "RunBag" and host.get("task") == "BagInput" and host.get("ready"):
            break
        if host:
            g.step(4)
            continue
        menu = st.get("menu") or {}
        if not menu:
            g.tap("start", gap=6)
        elif menu.get("entry") or menu.get("locked"):
            g.step(4)
        elif menu.get("state") == "root":
            g.menu_action_to("BAG")
            g.tap("a", gap=4)
        else:
            g.step(4)
    else:
        raise AssertionError("FieldBag never became ready for TOSS")

    # 2. Switch pocket & select item row
    p_id = pocket_of(item)
    native_pocket = {0: 0, 4: 1, 1: 2}[p_id]
    for _ in range(20):
        host = g.st().get("native_party_bag_parent") or {}
        cur_p = int(host["bag_pocket"])
        if cur_p == native_pocket:
            break
        g.tap("right" if cur_p < native_pocket else "left", gap=4)
    rows = [r.rpartition("x")[0] for r in g.st()["bag"] if pocket_of(r.rpartition("x")[0]) == p_id]
    require(item in rows, f"{item} missing from pocket {p_id}: {rows}")
    target_row = rows.index(item)
    for _ in range(100):
        host = g.st().get("native_party_bag_parent") or {}
        cur_row = int(host["bag_row"][native_pocket]) + int(host["bag_scroll"][native_pocket])
        if cur_row == target_row:
            break
        g.tap("down" if cur_row < target_row else "up", gap=3)
    g.tap("a", gap=4)

    # 3. Choose TOSS in Context panel
    for _ in range(40):
        field = ((g.st().get("native_party_bag_parent") or {}).get("field_bag")) or {}
        if field.get("panel") == "Context":
            choices = field.get("choices") or []
            require("TOSS" in choices, f"TOSS not in {choices}")
            t_idx = choices.index("TOSS")
            cur = int(field.get("cursor") or 0)
            if cur == t_idx:
                g.tap("a", gap=4)
                break
            g.tap("down" if cur < t_idx else "up", gap=2)
        else:
            g.step(3)
    else:
        raise AssertionError(f"failed to select TOSS for {item}")

    # 4. Select quantity (if stack > 1), confirm YES, acknowledge Receipt, and close Bag
    for _ in range(160):
        host = g.st().get("native_party_bag_parent") or {}
        field = host.get("field_bag") or {}
        panel = field.get("panel")
        if panel == "Quantity":
            cur_q = int(field.get("quantity") or 1)
            if cur_q == qty:
                g.tap("a", gap=4)
            else:
                # Quantity wraps 1 <-> max_qty; choose shorter direction
                up_dist = (qty - cur_q) % before
                down_dist = (cur_q - qty) % before
                g.tap("up" if up_dist <= down_dist else "down", gap=2)
        elif panel == "Confirm":
            g.tap("a", gap=4)
        elif panel == "Receipt":
            g.tap("a", gap=4)
        elif field.get("stage") == "Active" and host.get("task") == "BagInput" and host.get("ready"):
            if g.bag_count(item) == before - qty:
                break
            g.step(3)
        else:
            g.step(3)

    _close_to_overworld(g)
    require(g.bag_count(item) == before - qty, f"expected {before - qty} {item} after toss, got {g.bag_count(item)}")


def _trigger_safari_grass_battle(g: Game, *, tries: int = 80) -> dict:
    """Walk the `SafariZone_Center` grass strip `(16..22, 28)` until a Safari battle opens
    and reach `b['phase'] == 'menu'`."""
    require(g.st()["map"] == "SafariZone_Center" and g.st()["safari"][0] == 1,
            f"must be inside active SafariZone_Center, got {g.pos()} safari={g.st()['safari']}")
    for i in range(tries):
        dst = (16, 28) if i % 2 == 0 else (22, 28)
        g.nav_to(dst[0], dst[1], fight=False, avoid_grass=False, tries=25)
        if g.in_battle_chain():
            g.wait("battle", 600)
            return _wait_safari_menu(g)
    raise AssertionError(f"failed to trigger Safari grass battle at {g.pos()}")


def _wait_safari_menu(g: Game, *, tries: int = 160) -> dict:
    """Advance Safari battle intro/turn text until `phase == 'menu'`."""
    for _ in range(tries):
        b = g.battle_state()
        require(bool(b), "Safari battle ended unexpectedly before reaching menu")
        sel = (b.get("substitute_state") or {}).get("safari_selection") or {}
        if b.get("phase") == "menu" and (not sel or "Input" in (sel.get("controllers") or ["Input"])):
            return b
        pr = b.get("printer") or {}
        if pr.get("waiting_new_ab"):
            g.tap("a", gap=2)
        else:
            g.step(6)
    raise AssertionError(f"Safari battle never reached input-ready menu: {g.battle_state()}")


def _safari_battle_text(b: dict) -> str:
    parts = []
    if b.get("msg"):
        cleaned = str(b["msg"]).replace(" | ", " ").replace("\u2019", "'").replace("\u2018", "'")
        parts.append(" ".join(cleaned.split()))
    sel = (b.get("substitute_state") or {}).get("safari_selection") or {}
    nt = (sel.get("native_text") or {}).get("text")
    if nt:
        cleaned_nt = str(nt).replace(" | ", " ").replace("\u2019", "'").replace("\u2018", "'")
        parts.append(" ".join(cleaned_nt.split()))
    return " || ".join(parts)


def _safari_next_menu_ready(b: dict, prev_generation: int) -> bool:
    if b.get("phase") != "menu":
        return False
    sel = (b.get("substitute_state") or {}).get("safari_selection") or {}
    return int(sel.get("generation") or 0) > prev_generation and "Input" in (sel.get("controllers") or [])


def _walk_door(g: Game, stand: tuple[int, int], direction: str, expect_map: str, *, elev_aware: bool = True):
    """Walk to `stand` (keeping `MAX_REPEL` active if available), face `direction`, and step through warp."""
    for _ in range(12):
        st = g.st()
        if st["map"] == expect_map:
            return st
        if not st.get("repel") and g.bag_count("MAX_REPEL") > 0:
            g.field_use_item("MAX_REPEL")
        if (st["x"], st["y"]) != stand:
            g.nav_to(stand[0], stand[1], tries=120, avoid_grass=True, elev_aware=elev_aware, fight=False)
            if g.in_battle_chain():
                g.wait("battle", 600)
                _wait_safari_menu(g)
                g.battle_menu_to(3)
                g.tap("a", gap=3)
                _settle_safari_battle_exit(g)
                continue
        g.face(direction)
        g.d.press(direction)
        for _ in range(40):
            g.step(6)
            if g.st()["map"] == expect_map:
                g.wait("control_ready", 300)
                return g.st()
    raise AssertionError(f"failed to warp from {stand} ({direction}) to {expect_map}: at {g.pos()}")


def _step_off_safari_mouth(g: Game):
    """Step 1 tile off a warp landing mat inside Safari Zone so BFS starts on ordinary floor."""
    st = g.st()
    grid = g.grid()
    x, y = st["x"], st["y"]
    if grid["grid"][y][x] not in ("w", "a"):
        return st
    for dx, dy, btn in ((0, -1, "up"), (0, 1, "down"), (1, 0, "right"), (-1, 0, "left")):
        nx, ny = x + dx, y + dy
        if 0 <= nx < grid["w"] and 0 <= ny < grid["h"] and grid["grid"][ny][nx] == ".":
            g.face(btn)
            g.d.press(btn)
            g.step(20)
            return g.st()
    return g.st()


def _settle_safari_battle_exit(g: Game, *, tries: int = 160):
    for _ in range(tries):
        st = g.st()
        if not g.in_battle_chain(st) and st["mode"] == "overworld":
            return st
        b = st.get("battle") or {}
        pr = b.get("printer") or {}
        if pr.get("waiting_new_ab"):
            g.tap("a", gap=2)
        else:
            g.step(6)
    raise AssertionError(f"Safari battle did not return to overworld: {g.st()}")


# ==============================================================================
# Case 1: Entrance Gate ¥500, Short-Money, NO, & Full-PC Refusals
# ==============================================================================

@case(
    "sz01-gate-entry-500-yen-short-money-no-and-full-pc-refusals",
    "Entrance gate `(4, 3)`: `¥499` short-money refusal, `NO` (`B`) refusal, full PC (`6 + 14x30`) refusal, & `¥500` `YES` entry",
)
def sz01_gate_entry_500_yen_short_money_no_and_full_pc_refusals():
    # 1a. Short money (`money == 499` < ¥500) -> refused & walked back to `(4, 4)`
    sb_short = SaveBuilder()
    sb_short.party_add("CHARIZARD", 50, moves=["SLASH"])
    sb_short.money(499)
    sb_short.position("FuchsiaCity_SafariZone_Entrance", 4, 4)
    g1, work1 = _boot_builder(sb_short)
    try:
        g1.face("up")
        g1.d.press("up")
        g1.step(18)
        _, ask1 = _wait_yesno(g1, "sz01 short-money ask")
        require(any("500" in t and "SAFARI GAME" in t for t in ask1), f"missing ¥500 Safari prompt: {ask1}")
        _answer_yesno(g1, True)
        ref1 = _settle_field_scene(
            g1,
            lambda s: s["mode"] == "overworld" and not s.get("script") and not s.get("locked") and (s["x"], s["y"]) == (4, 4),
            "sz01 short-money walk-back",
        )
        st1 = g1.st()
        require(any("not enough money" in t.lower() for t in ref1), f"expected NotEnoughMoney text: {ref1}")
        require(g1.pos() == ("FuchsiaCity_SafariZone_Entrance", 4, 4), f"expected walk-back to (4, 4), got {g1.pos()}")
        require(st1["safari"] == [0, 0] and st1["money"] == 499 and g1.bag_count("SAFARI_BALL") == 0,
                f"short-money refusal mutated state: safari={st1['safari']}, money={st1['money']}, balls={g1.bag_count('SAFARI_BALL')}")
    finally:
        _close(g1, work1)

    # 1b. Full PC (`len(party) == 6` AND all `14 x 30 = 420` box slots full) -> refused without deducting ¥500!
    sb_full = SaveBuilder()
    for _ in range(6):
        sb_full.party_add("PIDGEY", 10, moves=["TACKLE"])
    template_mon = sb_full._build_mon("RATTATA", 5, moves=["TACKLE"])
    for box_i in range(14):
        # Populate 29 via template copy + 1 via `pc_box_add` so all 420 mons have valid Gen-3 stats
        sb_full.data["pc_boxes"][box_i]["mons"] = [dict(template_mon, personality=template_mon["personality"] + box_i * 30 + k) for k in range(29)]
        sb_full.pc_box_add(box_i, "RATTATA", 5)
    sb_full.money(1000)
    sb_full.position("FuchsiaCity_SafariZone_Entrance", 4, 4)
    g2, work2 = _boot_builder(sb_full)
    try:
        g2.face("up")
        g2.d.press("up")
        g2.step(18)
        _wait_yesno(g2, "sz01 full-PC ask")
        _answer_yesno(g2, True)
        ref2 = _settle_field_scene(
            g2,
            lambda s: s["mode"] == "overworld" and not s.get("script") and not s.get("locked") and (s["x"], s["y"]) == (4, 4),
            "sz01 full-PC walk-back",
        )
        st2 = g2.st()
        require(any("box" in t.lower() and "full" in t.lower() for t in ref2),
                f"expected PC Box full refusal message, got: {ref2}")
        require(g2.pos() == ("FuchsiaCity_SafariZone_Entrance", 4, 4), f"expected (4, 4), got {g2.pos()}")
        require(st2["money"] == 1000 and st2["safari"] == [0, 0] and g2.bag_count("SAFARI_BALL") == 0,
                f"full-PC refusal must not charge ¥500 or start Safari: money={st2['money']}, safari={st2['safari']}")
    finally:
        _close(g2, work2)

    # 1c. `NO` (`B`) refusal keeps money intact, then `YES` (`money == 500`) deducts ¥500 & enters `SafariZone_Center (26, 30)`!
    sb_ok = SaveBuilder()
    sb_ok.party_add("CHARIZARD", 50, moves=["SLASH"])
    sb_ok.money(500)
    sb_ok.position("FuchsiaCity_SafariZone_Entrance", 4, 4)
    g3, work3 = _boot_builder(sb_ok)
    try:
        g3.face("up")
        g3.d.press("up")
        g3.step(18)
        _wait_yesno(g3, "sz01 NO refusal ask")
        _answer_yesno(g3, False, use_b_for_no=True)
        ref3 = _settle_field_scene(
            g3,
            lambda s: s["mode"] == "overworld" and not s.get("script") and not s.get("locked") and (s["x"], s["y"]) == (4, 4),
            "sz01 NO walk-back",
        )
        st3_no = g3.st()
        require(any("come again" in t.lower() for t in ref3), f"expected ComeAgain text on NO: {ref3}")
        require(g3.pos() == ("FuchsiaCity_SafariZone_Entrance", 4, 4) and st3_no["money"] == 500 and st3_no["safari"] == [0, 0],
                f"NO refusal must walk back to (4, 4) with ¥500 intact: pos={g3.pos()}, st={st3_no}")

        entry_texts = _enter_safari_from_gate(g3)
        st3_yes = g3.st()
        require(any("30 SAFARI BALLS" in t for t in entry_texts), f"expected 30 SAFARI BALLS fanfare text: {entry_texts}")
        require(st3_yes["money"] == 0 and st3_yes["safari"] == [1, 600] and g3.bag_count("SAFARI_BALL") == 30,
                f"paid gate entry state mismatch: {st3_yes}")
    finally:
        _close(g3, work3, "sz01")


# ==============================================================================
# Case 2: START -> RETIRE Menu & South Gate Early Exit (NO vs YES)
# ==============================================================================

@case(
    "sz02-retire-menu-and-south-gate-exit-no-vs-yes",
    "`START -> RETIRE` (`NO` stays vs `YES` exits) and South Gate `(26, 30)` early-exit (`NO` re-enters vs `YES` strips balls)",
)
def sz02_retire_menu_and_south_gate_exit_no_vs_yes():
    sb = SaveBuilder()
    sb.party_add("CHARIZARD", 50, moves=["SLASH"])
    sb.money(2500)
    sb.position("FuchsiaCity_SafariZone_Entrance", 4, 4)
    g, work = _boot_builder(sb)
    try:
        _enter_safari_from_gate(g)

        # Step 1 tile north onto `(26, 29)` -> 599 steps left
        g.face("up")
        g.d.press("up")
        g.step(20)
        require(g.pos() == ("SafariZone_Center", 26, 29) and g.st()["safari"] == [1, 599],
                f"expected (26, 29) with [1, 599], got {g.pos()} {g.st()['safari']}")

        # 1. Press START -> verify row 0 is "RETIRE" (and "SAVE" is absent) -> choose RETIRE -> NO (B)
        g.tap("start", gap=8)
        for _ in range(40):
            menu = g.st().get("menu") or {}
            if menu.get("state") == "root" and not menu.get("entry") and not menu.get("locked"):
                break
            g.step(4)
        menu = g.st().get("menu") or {}
        root_items = menu.get("root_items") or []
        require(root_items and root_items[0] == "RETIRE" and "SAVE" not in root_items,
                f"Safari START menu must have RETIRE at row 0 and no SAVE: {root_items}")
        g.menu_cursor_to("cursor", 0)
        g.tap("a", gap=4)
        _, retire_ask = _wait_yesno(g, "sz02 RETIRE NO ask")
        require(any("exit" in t.lower() or "retire" in t.lower() for t in retire_ask),
                f"expected RetirePrompt question: {retire_ask}")
        _answer_yesno(g, False, use_b_for_no=True)
        _settle_field_scene(
            g,
            lambda s: s["mode"] == "overworld" and not s.get("script") and not s.get("locked"),
            "sz02 RETIRE NO cancel",
        )
        require(g.pos() == ("SafariZone_Center", 26, 29) and g.st()["safari"] == [1, 599] and g.bag_count("SAFARI_BALL") == 30,
                f"RETIRE -> NO must preserve Safari state: pos={g.pos()}, safari={g.st()['safari']}, balls={g.bag_count('SAFARI_BALL')}")

        # 2. Step DOWN onto South Gate `(26, 30)` -> Entrance early-exit prompt -> NO returns to `(26, 30)` keeping steps & balls!
        g.face("down")
        g.d.press("down")
        for _ in range(40):
            g.step(6)
            if g.st()["map"] == "FuchsiaCity_SafariZone_Entrance":
                break
        require(g.st()["map"] == "FuchsiaCity_SafariZone_Entrance", f"South Gate mat must warp to Entrance, got {g.pos()}")
        _, gate_ask1 = _wait_yesno(g, "sz02 South Gate NO ask")
        require(any("early" in t.lower() or "leave" in t.lower() for t in gate_ask1),
                f"expected ExitEarly question: {gate_ask1}")
        _answer_yesno(g, False, use_b_for_no=False)  # test DOWN + A on NO
        _settle_field_scene(
            g,
            lambda s: s["map"] == "SafariZone_Center" and s["mode"] == "overworld" and not s.get("script") and not s.get("locked"),
            "sz02 South Gate NO return to SafariZone_Center",
        )
        require(g.pos() == ("SafariZone_Center", 26, 30) and g.st()["safari"] == [1, 599] and g.bag_count("SAFARI_BALL") == 30,
                f"South Gate -> NO must return to Center (26, 30) keeping steps & balls: pos={g.pos()}, safari={g.st()['safari']}")

        # 3. START -> RETIRE -> YES (A) warps out to Entrance, clears safari=[0, 0] & SAFARI_BALL=0!
        g.tap("start", gap=8)
        for _ in range(40):
            menu = g.st().get("menu") or {}
            if menu.get("state") == "root" and not menu.get("entry") and not menu.get("locked"):
                break
            g.step(4)
        g.menu_cursor_to("cursor", 0)
        g.tap("a", gap=4)
        _wait_yesno(g, "sz02 RETIRE YES ask")
        _answer_yesno(g, True)
        _settle_field_scene(
            g,
            lambda s: (
                s["map"] == "FuchsiaCity_SafariZone_Entrance"
                and s["mode"] == "overworld"
                and not s.get("script")
                and not s.get("locked")
                and s["safari"] == [0, 0]
            ),
            "sz02 RETIRE YES exit",
        )
        # `ExitWarpIn` walks 2 tiles south from (4, 1) to (4, 3); step 1 tile south to (4, 4) cleanly
        if g.pos() == ("FuchsiaCity_SafariZone_Entrance", 4, 3):
            g.face("down")
            g.d.press("down")
            g.step(18)
        st_ret = g.st()
        require(g.pos() == ("FuchsiaCity_SafariZone_Entrance", 4, 4), f"expected Entrance (4, 4), got {g.pos()}")
        require(st_ret["safari"] == [0, 0] and g.bag_count("SAFARI_BALL") == 0 and st_ret["money"] == 2000,
                f"RETIRE -> YES must clear Safari mode & balls without charging: {st_ret}")

        # 4. Re-enter Safari Zone (`money`: 2000 -> 1500), step UP then DOWN onto `(26, 30)` -> South Gate YES exits & strips balls!
        _enter_safari_from_gate(g)
        g.face("up")
        g.d.press("up")
        g.step(20)
        g.face("down")
        g.d.press("down")
        for _ in range(40):
            g.step(6)
            if g.st()["map"] == "FuchsiaCity_SafariZone_Entrance":
                break
        _wait_yesno(g, "sz02 South Gate YES ask")
        _answer_yesno(g, True)
        exit_texts = _settle_field_scene(
            g,
            lambda s: (
                s["map"] == "FuchsiaCity_SafariZone_Entrance"
                and s["mode"] == "overworld"
                and not s.get("script")
                and not s.get("locked")
                and s["safari"] == [0, 0]
            ),
            "sz02 South Gate YES exit",
        )
        if g.pos() == ("FuchsiaCity_SafariZone_Entrance", 4, 3):
            g.face("down")
            g.d.press("down")
            g.step(18)
        st_gate = g.st()
        require(any("return any safari balls" in t.lower() for t in exit_texts),
                f"expected PleaseReturnSafariBalls dialogue: {exit_texts}")
        require(g.pos() == ("FuchsiaCity_SafariZone_Entrance", 4, 4) and st_gate["safari"] == [0, 0]
                and g.bag_count("SAFARI_BALL") == 0 and st_gate["money"] == 1500,
                f"South Gate -> YES exit mismatch: pos={g.pos()}, st={st_gate}")
    finally:
        _close(g, work, "sz02")


# ==============================================================================
# Case 3: 600-Step Timer Expiry PA Ding-Dong & Automatic Warp-Out
# ==============================================================================

@case(
    "sz03-600-step-timer-expiry-pa-warp-out",
    "Walk down the 600-step counter on non-grass floor to `5 -> 0` -> PA `'Ding-dong! Time's up!'` -> automatic warp-out & ball strip",
)
def sz03_600_step_timer_expiry_pa_warp_out():
    sb = SaveBuilder()
    sb.party_add("CHARIZARD", 50, moves=["SLASH"])
    sb.money(2000)
    sb.position("FuchsiaCity_SafariZone_Entrance", 4, 4)
    g, work = _boot_builder(sb)
    try:
        # Note: `Overworld_ResetStateOnContinue` intentionally clears `safari_active` on `--load`,
        # so enter via the real Entrance gate and fast-pace along the grass-free `y = 29` floor (`x = 9..42`)
        # down to `safari_steps == 5`, then step the final 5 steps one by one!
        _enter_safari_from_gate(g)
        g.nav_to(26, 29, avoid_grass=True)

        while g.st()["safari"][1] > 40:
            st = g.st()
            btn = "left" if st["x"] > 26 else "right"
            g.d.drive([btn] * 180, frames=360)
        while g.st()["safari"][1] > 5:
            st = g.st()
            btn = "left" if st["x"] > 26 else "right"
            g.face(btn)
            g.d.press(btn)
            g.step(18)

        require(g.st()["safari"] == [1, 5] and g.bag_count("SAFARI_BALL") == 30,
                f"expected exact [1, 5] steps & 30 balls before final countdown, got {g.st()['safari']}")

        # Walk the final 5 steps one tile at a time on non-grass floor (`y = 29`)
        countdown = []
        for _ in range(5):
            st_before = g.st()
            btn = "right" if st_before["x"] < 35 else "left"
            g.face(btn)
            g.d.press(btn)
            g.step(20)
            st_now = g.st()
            countdown.append(st_now["safari"][1])
        require(countdown == [4, 3, 2, 1, 0], f"expected 5-step countdown [4, 3, 2, 1, 0], got {countdown}")

        pa_texts = _settle_field_scene(
            g,
            lambda s: (
                s["map"] == "FuchsiaCity_SafariZone_Entrance"
                and s["mode"] == "overworld"
                and not s.get("script")
                and not s.get("locked")
                and s["safari"] == [0, 0]
            ),
            "sz03 PA TimesUp warp-out",
        )
        if g.pos() == ("FuchsiaCity_SafariZone_Entrance", 4, 3):
            g.face("down")
            g.d.press("down")
            g.step(18)
        st_end = g.st()
        joined = " | ".join(pa_texts)
        require("Ding-dong!" in joined and "Time's up!" in joined,
                f"expected PA 'Ding-dong! Time's up!' announcement, got: {pa_texts}")
        require("fair share" in joined.lower(), f"expected ExitWarpIn attendant farewell, got: {pa_texts}")
        require(g.pos() == ("FuchsiaCity_SafariZone_Entrance", 4, 4), f"expected Entrance (4, 4), got {g.pos()}")
        require(st_end["safari"] == [0, 0] and g.bag_count("SAFARI_BALL") == 0 and st_end["money"] == 1500,
                f"PA expiry final state mismatch: {st_end}")
    finally:
        _close(g, work, "sz03")


# ==============================================================================
# Case 4: Safari 2x2 Battle Menu Cursor & 100% Guaranteed RUN
# ==============================================================================

@case(
    "sz04-safari-battle-menu-and-guaranteed-run",
    "Safari `2x2` battle menu (`0=BALL`, `1=BAIT`, `2=ROCK`, `3=RUN`) cursor clamping & 100% guaranteed `RUN` with Lv5 Slowpoke",
)
def sz04_safari_battle_menu_and_guaranteed_run():
    sb = SaveBuilder()
    # Lv5 SLOWPOKE (very low speed) proves Safari RUN never fails the normal wild speed check!
    sb.party_add("SLOWPOKE", 5, moves=["TACKLE"])
    sb.money(2000)
    sb.position("FuchsiaCity_SafariZone_Entrance", 4, 4)
    g, work = _boot_builder(sb)
    try:
        _enter_safari_from_gate(g)

        for run_idx in range(2):
            b0 = _trigger_safari_grass_battle(g)
            sel0 = (b0.get("substitute_state") or {}).get("safari_selection") or {}
            require(b0.get("cursor") == 0 and sel0.get("shown_balls") == 30,
                    f"Safari menu must start on cursor 0 (BALL) with 30 shown_balls: b={b0}")

            # Verify 2-bit 2x2 grid clamping:
            # Top-Left (0: BALL) -> UP/LEFT clamp at 0
            g.tap("up", gap=2)
            g.tap("left", gap=2)
            require(g.battle_state().get("cursor") == 0, "UP/LEFT from cursor 0 must clamp at 0")

            # RIGHT -> Top-Right (1: BAIT); RIGHT/UP clamp at 1
            g.tap("right", gap=2)
            require(g.battle_state().get("cursor") == 1, f"RIGHT from 0 must reach 1 (BAIT), got {g.battle_state().get('cursor')}")
            g.tap("right", gap=2)
            g.tap("up", gap=2)
            require(g.battle_state().get("cursor") == 1, "RIGHT/UP from cursor 1 must clamp at 1")

            # LEFT -> 0, DOWN -> Bottom-Left (2: ROCK); DOWN/LEFT clamp at 2
            g.tap("left", gap=2)
            g.tap("down", gap=2)
            require(g.battle_state().get("cursor") == 2, f"LEFT+DOWN must reach 2 (ROCK), got {g.battle_state().get('cursor')}")
            g.tap("down", gap=2)
            g.tap("left", gap=2)
            require(g.battle_state().get("cursor") == 2, "DOWN/LEFT from cursor 2 must clamp at 2")

            # RIGHT -> Bottom-Right (3: RUN); RIGHT/DOWN clamp at 3
            g.tap("right", gap=2)
            require(g.battle_state().get("cursor") == 3, f"RIGHT from 2 must reach 3 (RUN), got {g.battle_state().get('cursor')}")
            g.tap("right", gap=2)
            g.tap("down", gap=2)
            require(g.battle_state().get("cursor") == 3, "RIGHT/DOWN from cursor 3 must clamp at 3")

            # Confirm RUN (`A` on cursor 3) -> guaranteed "Got away safely!" with SAFARI_BALL == 30
            g.tap("a", gap=2)
            seen_run_msg = False
            for _ in range(120):
                st = g.st()
                b = st.get("battle") or {}
                if "Got away safely!" in _safari_battle_text(b):
                    seen_run_msg = True
                if not g.in_battle_chain(st) and st["mode"] == "overworld":
                    break
                pr = b.get("printer") or {}
                if pr.get("waiting_new_ab"):
                    g.tap("a", gap=2)
                else:
                    g.step(6)
            st_after = g.st()
            require(seen_run_msg, f"run #{run_idx + 1} never printed 'Got away safely!'")
            require(st_after["map"] == "SafariZone_Center" and st_after["safari"][0] == 1 and g.bag_count("SAFARI_BALL") == 30,
                    f"RUN must return to SafariZone_Center with 30 SAFARI_BALLs intact: {st_after}")
    finally:
        _close(g, work, "sz04")


# ==============================================================================
# Case 5: Safari Battle BAIT ("eating") & ROCK ("angry") States
# ==============================================================================

@case(
    "sz05-safari-battle-bait-eating-and-rock-angry-states",
    "`BAIT` (`cursor=1`: `'threw some BAIT'` / `'eating'`, halves catch factor) & `ROCK` (`cursor=2`: `'threw a ROCK'` / `'angry'`, doubles catch factor)",
)
def sz05_safari_battle_bait_eating_and_rock_angry_states():
    sb = SaveBuilder()
    sb.party_add("CHARIZARD", 50, moves=["SLASH"])
    sb.money(2000)
    sb.position("FuchsiaCity_SafariZone_Entrance", 4, 4)
    g, work = _boot_builder(sb)
    try:
        _enter_safari_from_gate(g)

        verified_bait = False
        verified_rock = False

        for _ in range(8):
            if verified_bait and verified_rock:
                break
            b = _trigger_safari_grass_battle(g)

            # 1. Test BAIT (cursor == 1, Top-Right)
            if not verified_bait and g.battle_state():
                _wait_safari_menu(g)
                sel_before = (g.battle_state().get("substitute_state") or {}).get("safari_selection") or {}
                cf_before = int(sel_before["catch_factor"])
                gen_before = int(sel_before["generation"])
                g.battle_menu_to(1)
                g.tap("a", gap=2)
                bait_texts: list[str] = []
                fled = False
                for _ in range(280):
                    b_cur = g.battle_state()
                    if not b_cur:
                        fled = True
                        break
                    t = _safari_battle_text(b_cur)
                    if t and (not bait_texts or bait_texts[-1] != t):
                        bait_texts.append(t)
                    if _safari_next_menu_ready(b_cur, gen_before):
                        break
                    pr = b_cur.get("printer") or {}
                    if pr.get("waiting_new_ab"):
                        g.tap("a", gap=2)
                    else:
                        g.step(5)
                joined_bait = " || ".join(bait_texts)
                require("threw some BAIT" in joined_bait, f"BAIT must print 'threw some BAIT': {bait_texts}")
                require(g.bag_count("SAFARI_BALL") == 30, f"BAIT must not consume SAFARI_BALL: {g.bag_count('SAFARI_BALL')}")
                if not fled and g.battle_state():
                    sel_after_bait = (g.battle_state().get("substitute_state") or {}).get("safari_selection") or {}
                    require("is eating!" in joined_bait, f"watching foe after BAIT must print 'is eating!': {bait_texts}")
                    require(int(sel_after_bait["bait"]) >= 1 and int(sel_after_bait["rock"]) == 0,
                            f"BAIT must set bait>=1 and rock=0: {sel_after_bait}")
                    require(int(sel_after_bait["catch_factor"]) == max(3, cf_before // 2),
                            f"BAIT must halve catch_factor ({cf_before} -> {sel_after_bait['catch_factor']})")
                    verified_bait = True
                else:
                    _settle_safari_battle_exit(g)
                    continue

            # 2. Test ROCK (cursor == 2, Bottom-Left) — also verifies ROCK clears BAIT and doubles catch_factor!
            if not verified_rock and g.battle_state():
                _wait_safari_menu(g)
                sel_before_r = (g.battle_state().get("substitute_state") or {}).get("safari_selection") or {}
                cf_before_r = int(sel_before_r["catch_factor"])
                gen_before_r = int(sel_before_r["generation"])
                g.battle_menu_to(2)
                g.tap("a", gap=2)
                rock_texts: list[str] = []
                fled = False
                for _ in range(280):
                    b_cur = g.battle_state()
                    if not b_cur:
                        fled = True
                        break
                    t = _safari_battle_text(b_cur)
                    if t and (not rock_texts or rock_texts[-1] != t):
                        rock_texts.append(t)
                    if _safari_next_menu_ready(b_cur, gen_before_r):
                        break
                    pr = b_cur.get("printer") or {}
                    if pr.get("waiting_new_ab"):
                        g.tap("a", gap=2)
                    else:
                        g.step(5)
                joined_rock = " || ".join(rock_texts)
                require("threw a ROCK" in joined_rock, f"ROCK must print 'threw a ROCK': {rock_texts}")
                require(g.bag_count("SAFARI_BALL") == 30, f"ROCK must not consume SAFARI_BALL: {g.bag_count('SAFARI_BALL')}")
                if not fled and g.battle_state():
                    sel_after_rock = (g.battle_state().get("substitute_state") or {}).get("safari_selection") or {}
                    require("is angry!" in joined_rock, f"watching foe after ROCK must print 'is angry!': {rock_texts}")
                    require(int(sel_after_rock["rock"]) >= 1 and int(sel_after_rock["bait"]) == 0,
                            f"ROCK must set rock>=1 and clear bait=0: {sel_after_rock}")
                    require(int(sel_after_rock["catch_factor"]) == min(20, cf_before_r * 2),
                            f"ROCK must double catch_factor ({cf_before_r} -> {sel_after_rock['catch_factor']})")
                    verified_rock = True
                else:
                    _settle_safari_battle_exit(g)
                    continue

            # Exit remaining battle cleanly via RUN
            if g.battle_state():
                _wait_safari_menu(g)
                g.battle_menu_to(3)
                g.tap("a", gap=2)
            _settle_safari_battle_exit(g)

        require(verified_bait and verified_rock,
                f"failed to observe both BAIT/eating ({verified_bait}) and ROCK/angry ({verified_rock})")
        require(g.bag_count("SAFARI_BALL") == 30, "BAIT/ROCK/RUN must leave all 30 SAFARI_BALLs untouched")
    finally:
        _close(g, work, "sz05")


# ==============================================================================
# Case 6: SAFARI_BALL Capture to Party & Full-Party PC Box Transfer
# ==============================================================================

def _catch_one_safari_mon(g: Game, *, max_visits: int = 3) -> list[str]:
    """Encounter Safari grass wild mons and throw `SAFARI_BALL` (`cursor == 0`) until one is caught."""
    texts: list[str] = []
    for _ in range(max_visits):
        if g.st()["safari"][0] == 0 or g.bag_count("SAFARI_BALL") == 0:
            if g.st()["map"] != "FuchsiaCity_SafariZone_Entrance":
                g.tap("start", gap=6)
                for _ in range(30):
                    m = g.st().get("menu") or {}
                    if m.get("state") == "root" and not m.get("entry") and not m.get("locked"):
                        break
                    g.step(4)
                g.menu_cursor_to("cursor", 0)
                g.tap("a", gap=4)
                _wait_yesno(g, "re-entry retire")
                _answer_yesno(g, True)
                _settle_field_scene(g, lambda s: s["map"] == "FuchsiaCity_SafariZone_Entrance" and s["safari"] == [0, 0] and not s.get("script"), "retire")
            _enter_safari_from_gate(g)

        while g.st()["safari"][0] == 1 and g.bag_count("SAFARI_BALL") > 1:
            _trigger_safari_grass_battle(g)
            while g.battle_state() and g.bag_count("SAFARI_BALL") > 1:
                b_menu = _wait_safari_menu(g)
                gen_before = int(((b_menu.get("substitute_state") or {}).get("safari_selection") or {}).get("generation") or 0)
                balls_before = g.bag_count("SAFARI_BALL")
                g.battle_menu_to(0)
                g.tap("a", gap=2)
                caught = False
                for _ in range(500):
                    st = g.st()
                    b = st.get("battle") or {}
                    if not b:
                        break
                    t = _safari_battle_text(b)
                    if t and (not texts or texts[-1] != t):
                        texts.append(t)
                    if "Gotcha!" in t or b.get("phase") == "nickname_ask":
                        caught = True
                    if _safari_next_menu_ready(b, gen_before):
                        break
                    g._advance_capture_page(b)
                require(g.bag_count("SAFARI_BALL") == balls_before - 1,
                        f"throwing SAFARI_BALL must decrement count ({balls_before} -> {g.bag_count('SAFARI_BALL')})")
                if caught:
                    for _ in range(600):
                        b2 = g.battle_state()
                        if not b2:
                            break
                        t2 = _safari_battle_text(b2)
                        if t2 and (not texts or texts[-1] != t2):
                            texts.append(t2)
                        g._advance_capture_page(b2)
                    _settle_safari_battle_exit(g)
                    return texts
            if g.battle_state():
                _wait_safari_menu(g)
                g.battle_menu_to(3)
                g.tap("a", gap=2)
            _settle_safari_battle_exit(g)
    raise AssertionError("failed to catch a Safari Zone Pokémon within budget")


@case(
    "sz06-safari-ball-capture-to-party-and-full-party-pc-box",
    "`SAFARI_BALL` (`cursor=0`) catch into party (`1 -> 2`, `pokeball == 5`) & full-party (`6/6`) transfer into PC Box 1",
)
def sz06_safari_ball_capture_to_party_and_full_party_pc_box():
    # 1. Non-full party (1 -> 2): caught Safari Pokémon joins party[1] with `pokeball == 5` (SAFARI_BALL)
    sb1 = SaveBuilder()
    sb1.flag("FLAG_SYS_POKEDEX_GET", True)
    sb1.party_add("CHARIZARD", 50, moves=["SLASH"])
    sb1.money(5000)
    sb1.position("FuchsiaCity_SafariZone_Entrance", 4, 4)
    g1, work1 = _boot_builder(sb1)
    try:
        _enter_safari_from_gate(g1)
        _catch_one_safari_mon(g1)
        st1 = g1.st()
        require(len(st1["party"]) == 2, f"expected party size 2 after Safari catch, got {len(st1['party'])}")
        caught_party = st1["party"][1]
        require(caught_party["pokeball"] == SAFARI_BALL_ID,
                f"Safari catch must record pokeball={SAFARI_BALL_ID}, got {caught_party}")
        require(st1["safari"][0] == 1 and 0 < g1.bag_count("SAFARI_BALL") < 30,
                f"Safari mode must stay active with decremented balls: safari={st1['safari']}, balls={g1.bag_count('SAFARI_BALL')}")
    finally:
        _close(g1, work1)

    # 2. Full party (`len(party) == 6`): caught Safari Pokémon transfers automatically into PC Box 1!
    sb2 = SaveBuilder()
    sb2.flag("FLAG_SYS_POKEDEX_GET", True)
    for _ in range(6):
        sb2.party_add("PIDGEY", 20, moves=["TACKLE"])
    sb2.money(5000)
    sb2.position("FuchsiaCity_SafariZone_Entrance", 4, 4)
    g2, work2 = _boot_builder(sb2)
    try:
        _enter_safari_from_gate(g2)
        catch_texts = _catch_one_safari_mon(g2)
        st2 = g2.st()
        require(len(st2["party"]) == 6, f"party size must stay 6, got {len(st2['party'])}")
        require(any("BOX" in t for t in catch_texts),
                f"full-party Safari catch must announce PC BOX transfer: {catch_texts[-6:]}")
        g2.save()
        saved2 = json.loads(g2.save_path.read_text())
        box0 = saved2["pc_boxes"][0]["mons"]
        require(len(box0) == 1 and box0[0]["pokeball"] == SAFARI_BALL_ID,
                f"expected 1 Safari-Ball mon in BOX1 (`pokeball == 5`), got {box0}")
    finally:
        _close(g2, work2, "sz06")


# ==============================================================================
# Case 7: 0-Safari-Ball Exhaustion Announcer & Warp-Out
# ==============================================================================

@case(
    "sz07-last-safari-ball-exhaustion-announcer-warp-out",
    "Toss down to `1` `SAFARI_BALL`, throw last ball in grass battle -> `'You're out of SAFARI BALLS! Game over!'` -> Entrance `(4, 4)`",
)
def sz07_last_safari_ball_exhaustion_announcer_warp_out():
    sb = SaveBuilder()
    sb.flag("FLAG_SYS_POKEDEX_GET", True)
    sb.party_add("CHARIZARD", 50, moves=["SLASH"])
    sb.money(5000)
    sb.position("FuchsiaCity_SafariZone_Entrance", 4, 4)
    g, work = _boot_builder(sb)
    try:
        saw_midbattle_announcer = False
        for _ in range(4):
            _enter_safari_from_gate(g)
            # Toss 29 SAFARI_BALLs via real FieldBag inputs so exactly 1 SAFARI_BALL remains!
            _toss_bag_item(g, "SAFARI_BALL", 29)
            require(g.bag_count("SAFARI_BALL") == 1 and g.st()["safari"][0] == 1,
                    f"expected 1 SAFARI_BALL inside active Safari Zone, got balls={g.bag_count('SAFARI_BALL')} safari={g.st()['safari']}")

            b_bait_menu = _trigger_safari_grass_battle(g)
            # Optional BAIT first lowers catch_factor to 3 so the single ball almost always breaks free
            # (exercising the in-battle ANNOUNCER + ExitWalkIn `(4, 4)` branch).
            gen_bait = int(((b_bait_menu.get("substitute_state") or {}).get("safari_selection") or {}).get("generation") or 0)
            g.battle_menu_to(1)
            g.tap("a", gap=2)
            fled_on_bait = False
            for _ in range(240):
                b_cur = g.battle_state()
                if not b_cur:
                    fled_on_bait = True
                    break
                if _safari_next_menu_ready(b_cur, gen_bait):
                    break
                pr = b_cur.get("printer") or {}
                if pr.get("waiting_new_ab"):
                    g.tap("a", gap=2)
                else:
                    g.step(5)
            if fled_on_bait:
                _settle_safari_battle_exit(g)
                _trigger_safari_grass_battle(g)

            # Throw the LAST SAFARI_BALL (`cursor == 0`)!
            _wait_safari_menu(g)
            g.battle_menu_to(0)
            g.tap("a", gap=2)

            battle_msgs: list[str] = []
            caught_on_last = False
            for _ in range(600):
                b_cur = g.battle_state()
                if not b_cur:
                    break
                t = _safari_battle_text(b_cur)
                if t and (not battle_msgs or battle_msgs[-1] != t):
                    battle_msgs.append(t)
                if "Gotcha!" in t or b_cur.get("phase") == "nickname_ask":
                    caught_on_last = True
                g._advance_capture_page(b_cur)

            field_msgs = _settle_field_scene(
                g,
                lambda s: (
                    s["map"] == "FuchsiaCity_SafariZone_Entrance"
                    and s["mode"] == "overworld"
                    and not s.get("script")
                    and not s.get("locked")
                    and s["safari"] == [0, 0]
                ),
                "sz07 0-Safari-Ball warp-out",
            )
            st_out = g.st()
            require(st_out["safari"] == [0, 0] and g.bag_count("SAFARI_BALL") == 0,
                    f"0-ball exit must clear safari & balls: {st_out}")

            if not caught_on_last:
                joined_b = " | ".join(battle_msgs)
                require("out of SAFARI BALLS! Game over!" in joined_b,
                        f"expected mid-battle ANNOUNCER Game over message, got: {battle_msgs}")
                require(any("fair share" in m.lower() for m in field_msgs),
                        f"expected ExitWalkIn attendant message, got: {field_msgs}")
                require(g.pos() == ("FuchsiaCity_SafariZone_Entrance", 4, 4),
                        f"ExitWalkIn (`VAR_MAP_SCENE == 3`) must walk player out to (4, 4), got {g.pos()}")
                saw_midbattle_announcer = True
                break
            else:
                # Last-ball catch triggers PA OutOfBalls -> ExitWarpIn (4, 3); step down to (4, 4) and run next pass
                if g.pos() == ("FuchsiaCity_SafariZone_Entrance", 4, 3):
                    g.face("down")
                    g.d.press("down")
                    g.step(18)

        require(saw_midbattle_announcer, "never observed mid-battle last-ball exhaustion announcer branch")
    finally:
        _close(g, work, "sz07")


# ==============================================================================
# Case 8: Safari West Navigation & GOLD_TEETH Pickup
# ==============================================================================

@case(
    "sz08-safari-west-navigation-and-gold-teeth-pickup",
    "Traverse `SafariZone_Center -> East -> North -> West` with `MAX_REPEL` & elevation-aware BFS and collect `GOLD_TEETH` at `(28, 14)`",
)
def sz08_safari_west_navigation_and_gold_teeth_pickup():
    sb = SaveBuilder()
    # Lv60 lead exceeds all Safari wild levels (Lv22–31), so MAX_REPEL blocks 100% of grass encounters
    sb.party_add("CHARIZARD", 60, moves=["FLAMETHROWER", "SLASH"])
    sb.give_item("MAX_REPEL", 3)
    sb.money(3000)
    sb.position("FuchsiaCity_SafariZone_Entrance", 4, 4)
    g, work = _boot_builder(sb)
    try:
        _enter_safari_from_gate(g)
        g.field_use_item("MAX_REPEL")
        require(g.st().get("repel", 0) == 250, f"expected MAX_REPEL 250 steps, got {g.st().get('repel')}")

        # Center -> East ((42, 16) -> right -> (43, 16)) -> North ((9, 10) -> left -> (8, 10))
        # -> West via North's western mouth ((11, 33) -> down -> (11, 34) -> West (31, 5))
        _step_off_safari_mouth(g)
        _walk_door(g, (42, 16), "right", "SafariZone_East")
        _step_off_safari_mouth(g)
        _walk_door(g, (9, 10), "left", "SafariZone_North")
        _step_off_safari_mouth(g)
        _walk_door(g, (11, 33), "down", "SafariZone_West")
        _step_off_safari_mouth(g)

        require(g.st()["map"] == "SafariZone_West" and g.st()["safari"][0] == 1,
                f"expected active SafariZone_West, got {g.pos()} {g.st()['safari']}")

        # Navigate to `(28, 15)` facing `UP` at GOLD_TEETH item ball `(28, 14)`
        if not g.st().get("repel") and g.bag_count("MAX_REPEL") > 0:
            g.field_use_item("MAX_REPEL")
        g.nav_to(28, 15, tries=120, avoid_grass=True, elev_aware=True)
        require(g.npc_at(28, 14) is not None, f"GOLD_TEETH item ball must be present at (28, 14): {g.d.npcs()}")
        g.face("up")
        g.d.press("a")
        g.step(10)
        pickup_texts = _settle_field_scene(
            g,
            lambda s: (
                s["mode"] == "overworld"
                and not s.get("script")
                and not s.get("locked")
                and g.bag_count("GOLD_TEETH") == 1
            ),
            "sz08 GOLD_TEETH pickup",
        )
        st_end = g.st()
        require(any("GOLD TEETH" in t for t in pickup_texts), f"expected GOLD TEETH pickup message: {pickup_texts}")
        require(g.bag_count("GOLD_TEETH") == 1, f"expected GOLD_TEETH in bag: {st_end['bag']}")
        require("FLAG_HIDE_SAFARI_ZONE_WEST_GOLD_TEETH" in st_end["flags"],
                "expected FLAG_HIDE_SAFARI_ZONE_WEST_GOLD_TEETH to be set")
        require(g.npc_at(28, 14) is None, "GOLD_TEETH item ball sprite must disappear after pickup")
        require(st_end["safari"][0] == 1 and 0 < st_end["safari"][1] < 600,
                f"Safari step counter must have decremented along the walk: {st_end['safari']}")
    finally:
        _close(g, work, "sz08")


# ==============================================================================
# Case 9: Safari Secret House HM03 (Surf) Gift & Idempotency
# ==============================================================================

@case(
    "sz09-safari-secret-house-hm03-surf-gift-and-idempotency",
    "Navigate `SafariZone_West` cliffs into `SafariZone_SecretHouse` `(12, 7)` -> receive `HM03` (`FLAG_GOT_HM03`) & verify repeat-talk idempotency",
)
def sz09_safari_secret_house_hm03_surf_gift_and_idempotency():
    sb = SaveBuilder()
    sb.party_add("CHARIZARD", 60, moves=["FLAMETHROWER", "SLASH"])
    sb.party_add("LAPRAS", 40, moves=["ICE_BEAM"])
    sb.give_item("MAX_REPEL", 2)
    # Spawn at North->West western mouth landing `(31, 6)` in `SafariZone_West`
    sb.position("SafariZone_West", 31, 6)
    g, work = _boot_builder(sb)
    try:
        g.field_use_item("MAX_REPEL")

        # Navigate across `SafariZone_West` to Secret House door `(12, 7)` (stand at `(12, 8)`, step `UP`)
        _walk_door(g, (12, 8), "up", "SafariZone_SecretHouse")
        require(g.st()["map"] == "SafariZone_SecretHouse", f"expected SafariZone_SecretHouse, got {g.pos()}")
        _step_off_safari_mouth(g)

        # Walk to `(6, 6)`, face `UP` toward attendant at `(6, 5)`, and claim HM03!
        g.nav_to(6, 6, tries=60)
        require(g.npc_at(6, 5) is not None, "Secret House attendant missing at (6, 5)")
        g.face("up")
        g.d.press("a")
        g.step(10)
        gift_texts = _settle_field_scene(
            g,
            lambda s: (
                "FLAG_GOT_HM03" in s["flags"]
                and s["mode"] == "overworld"
                and not s.get("script")
                and not s.get("locked")
            ),
            "sz09 Secret House HM03 gift",
        )
        st1 = g.st()
        joined1 = " | ".join(gift_texts)
        require("SECRET HOUSE" in joined1 and "HM03" in joined1, f"expected Secret House HM03 speech: {gift_texts}")
        require(g.bag_count("HM03") == 1 and "FLAG_GOT_HM03" in st1["flags"],
                f"expected HM03 == 1 and FLAG_GOT_HM03 set: bag={st1['bag']}, flags_hm={[f for f in st1['flags'] if 'HM03' in f]}")

        # Talk a second time -> verify `ExplainSurf` dialogue & NO duplicate HM03!
        g.face("up")
        g.d.press("a")
        g.step(10)
        repeat_texts = _settle_field_scene(
            g,
            lambda s: s["mode"] == "overworld" and not s.get("script") and not s.get("locked"),
            "sz09 Secret House repeat talk",
        )
        require(any("SURF" in t for t in repeat_texts), f"expected SURF explanation on repeat talk: {repeat_texts}")
        require(g.bag_count("HM03") == 1, f"repeat talk must not grant duplicate HM03: count={g.bag_count('HM03')}")

        # Teach HM03 (`SURF`) to LAPRAS (slot 1) to verify reusable HM in TM_CASE
        moves = g.teach_machine("HM03", slot=1)
        require("SURF" in moves and g.bag_count("HM03") == 1, f"HM03 must teach SURF without consuming: moves={moves}")
    finally:
        _close(g, work, "sz09")


# ==============================================================================
# Case 10: Warden's House GOLD_TEETH -> HM04 (Strength) & Boulder Rare Candy
# ==============================================================================

@case(
    "sz10-wardens-house-gold-teeth-for-hm04-strength-and-boulder",
    "Warden mumbled speech before `GOLD_TEETH`, `GOLD_TEETH -> HM04` (`FLAG_GOT_HM04`), teach & use `STRENGTH`, push `(11, 6)` boulder, & pick up `RARE_CANDY`",
)
def sz10_wardens_house_gold_teeth_for_hm04_strength_and_boulder():
    # 10a. Before collecting GOLD_TEETH: Warden mumbles unintelligibly (`Hif fuff hefifoo!`) and gives no HM04
    sb_pre = SaveBuilder()
    sb_pre.party_add("CHARIZARD", 50, moves=["FLAMETHROWER", "SLASH"])
    sb_pre.position("FuchsiaCity_WardensHouse", 6, 8)
    g1, work1 = _boot_builder(sb_pre)
    try:
        g1.nav_to(3, 6, tries=60)
        g1.face("up")
        g1.d.press("a")
        g1.step(10)
        _, mumble_ask = _wait_yesno(g1, "sz10 Warden mumble YES/NO")
        require(any("Hif fuff hefifoo" in t for t in mumble_ask), f"expected Warden mumbled speech: {mumble_ask}")
        _answer_yesno(g1, True)
        mumble_yes = _settle_field_scene(
            g1,
            lambda s: s["mode"] == "overworld" and not s.get("script") and not s.get("locked"),
            "sz10 Warden mumble YES finish",
        )
        require(any("howhee" in t.lower() for t in mumble_yes), f"expected mumbled YES reply: {mumble_yes}")
        require(g1.bag_count("HM04") == 0 and "FLAG_GOT_HM04" not in g1.st()["flags"],
                "Warden must not grant HM04 without GOLD_TEETH")
    finally:
        _close(g1, work1)

    # 10b. With GOLD_TEETH (`FLAG_HIDE_SAFARI_ZONE_WEST_GOLD_TEETH` + `GOLD_TEETH` in bag) & `FLAG_BADGE04_GET`:
    #      exchange for HM04, teach STRENGTH, push `(11, 6)` boulder to `(10, 6)`, and pick up `(11, 5)` RARE_CANDY!
    sb = SaveBuilder()
    sb.party_add("CHARIZARD", 50, moves=["FLAMETHROWER", "SLASH"])
    sb.flag("FLAG_BADGE04_GET", True)
    sb.flag("FLAG_HIDE_SAFARI_ZONE_WEST_GOLD_TEETH", True)
    sb.give_item("GOLD_TEETH", 1)
    sb.position("FuchsiaCity_WardensHouse", 6, 8)
    g, work = _boot_builder(sb)
    try:
        g.nav_to(3, 6, tries=60)
        require(g.npc_at(3, 5) is not None, "Safari Warden NPC missing at (3, 5)")
        g.face("up")
        g.d.press("a")
        g.step(10)
        exchange_texts = _settle_field_scene(
            g,
            lambda s: (
                "FLAG_GOT_HM04" in s["flags"]
                and s["mode"] == "overworld"
                and not s.get("script")
                and not s.get("locked")
            ),
            "sz10 Warden GOLD_TEETH -> HM04 exchange",
        )
        st_hm = g.st()
        joined_ex = " | ".join(exchange_texts)
        require("popped in his teeth" in joined_ex and "HM04" in joined_ex,
                f"expected Warden teeth + HM04 dialogue: {exchange_texts}")
        require(g.bag_count("GOLD_TEETH") == 0 and g.bag_count("HM04") == 1 and "FLAG_GOT_HM04" in st_hm["flags"],
                f"expected GOLD_TEETH=0, HM04=1, FLAG_GOT_HM04 set: bag={st_hm['bag']}")

        # Talk again -> verify idempotency (`ExplainStrength`, still HM04 == 1)
        g.face("up")
        g.d.press("a")
        g.step(10)
        explain_texts = _settle_field_scene(
            g,
            lambda s: s["mode"] == "overworld" and not s.get("script") and not s.get("locked"),
            "sz10 Warden repeat talk",
        )
        require(any("STRENGTH" in t for t in explain_texts) and g.bag_count("HM04") == 1,
                f"expected ExplainStrength idempotency: {explain_texts}")

        # Teach HM04 (`STRENGTH`) to CHARIZARD (slot 0)
        moves = g.teach_machine("HM04", slot=0)
        require("STRENGTH" in moves and g.bag_count("HM04") == 1,
                f"HM04 must teach STRENGTH without consuming HM04: {moves}")

        # Walk to `(12, 6)` east of boulder at `(11, 6)`
        boulders = lambda: [(n["x"], n["y"]) for n in g.d.npcs() if n.get("sprite") == "pushable_boulder"]
        require(boulders() == [(11, 6)], f"expected Warden's boulder at (11, 6), got {boulders()}")
        g.nav_to(12, 6, tries=60)
        g.face("left")

        # Activate STRENGTH from `START -> POKéMON -> CHARIZARD -> STRENGTH`
        p.pick_field_move(g, "STRENGTH", slot=0)
        _settle_field_scene(
            g,
            lambda s: s["mode"] == "overworld" and not s.get("script") and not s.get("locked"),
            "sz10 use field move STRENGTH",
        )
        require("FLAG_SYS_USE_STRENGTH" in g.st()["flags"], "STRENGTH field move must set FLAG_SYS_USE_STRENGTH")

        # Push boulder 1 tile west from `(11, 6)` to `(10, 6)`
        g.face("left")
        g.d.drive(["left"], frames=24)
        for _ in range(180):
            if boulders() == [(10, 6)] and not g.st().get("locked") and not g.st().get("moving"):
                break
            g.step(6)
        require(boulders() == [(10, 6)], f"expected boulder pushed to (10, 6), got {boulders()}")

        # Enter opened nook `(11, 6)`, face `UP` toward `(11, 5)`, and collect `RARE_CANDY`!
        g.nav_to(11, 6, tries=40)
        require(g.npc_at(11, 5) is not None, "RARE_CANDY item ball missing at (11, 5)")
        g.face("up")
        g.d.press("a")
        g.step(10)
        candy_texts = _settle_field_scene(
            g,
            lambda s: (
                g.bag_count("RARE_CANDY") == 1
                and s["mode"] == "overworld"
                and not s.get("script")
                and not s.get("locked")
            ),
            "sz10 RARE_CANDY pickup",
        )
        require(any("RARE CANDY" in t for t in candy_texts), f"expected RARE CANDY pickup text: {candy_texts}")
        require(g.bag_count("RARE_CANDY") == 1 and "FLAG_HIDE_FUCHSIA_CITY_WARDENS_HOUSE_RARE_CANDY" in g.st()["flags"],
                f"expected RARE_CANDY=1 & hide flag set: bag={g.st()['bag']}")
        require(g.npc_at(11, 5) is None, "RARE_CANDY item ball sprite must vanish after pickup")
    finally:
        _close(g, work, "sz10")


# ==============================================================================
# Runner & CLI
# ==============================================================================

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
    print(f"\nSAFARI_ZONE {passed}/{total} PASS in {time.monotonic() - t0:.1f}s", flush=True)
    return passed, failed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", action="store_true", help="List all Safari Zone regression cases")
    ap.add_argument("--only", help="Comma-separated case IDs or short prefixes (e.g. sz01,sz05)")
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
