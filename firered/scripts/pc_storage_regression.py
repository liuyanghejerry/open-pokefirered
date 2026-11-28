#!/usr/bin/env python3
"""Dedicated FireRed (US BPRE v1.0) PC Storage & Item Storage Regression Suite (`ps01`–`ps10`).

Verifies end-to-end controller-driven PC Pokémon Storage, Player/Bedroom Item Storage,
PC Mailbox, Prof. Oak's PC rating, Sevii storage lockout, and Hall of Fame PC against
`pret/pokefirered` (`data/scripts/pc.inc`, `src/pokemon_storage_system*.c`,
`src/player_pc.c`, `src/item_pc.c`, `src/mail.c`, `src/pokedex.c`, `src/hall_of_fame.c`):
- `ps01`: Top-level PC selector (`SOMEONE'S PC` vs `BILL'S PC` via `FLAG_SYS_NOT_SOMEONES_PC`)
          and clean exit via `B` and `LOG OFF`.
- `ps02`: `DEPOSIT` into `BOX 2`, `WITHDRAW` back to party, and full PC box healing
          (HP restored to max, status cured to `"None"`, all move PP refilled).
- `ps03`: `MOVE POKéMON` (`Move` grab, `START` title bar scroll across `BOX 1` -> `BOX 3`
          -> `BOX 14` wrap -> `BOX 1`, `Place` in target slot, `Shift` swap, `BoxMenu`
          `JUMP`/`WALLPAPER`, and `PARTY PKMN` panel toggle).
- `ps04`: `MOVE ITEMS` (`Take` held item from boxed mon, `Give` to another boxed mon,
          `Switch` with a third boxed mon's item, and `Bag` `ItemToBag` return).
- `ps05`: Safety guards: last healthy mon `Store`/`Release` block alongside `0 HP` fainted
          mon + `Egg`, `Egg` deposit allowed, boxed `Egg` release block vs normal mon
          release, and held `ORANGE_MAIL` deposit block.
- `ps06`: Capacity guards: 30-slot full `BOX 1` deposit refusal (`"The BOX is full."`) with
          fallback to `BOX 2`, and 6-mon full-party `Withdraw` refusal (`"Your party's full!"`).
- `ps07`: Sevii Island `OneIsland_PokemonCenter_1F` `FLAG_SYS_PC_STORAGE_DISABLED` gate
          (`EventScript_PCDisabled` blocks PC services and returns to overworld; clearing
          the flag restores normal access).
- `ps08`: `{PLAYER}'s PC` & Bedroom PC Item Storage matrix: empty `WITHDRAW ITEM`
          (`"There are no items."`), single & partial-stack `DEPOSIT ITEM`, 30-stack PC
          capacity refusal, `WITHDRAW`, `GIVE` to party mon, `SELECT` slot reorder, and
          full-Bag refusal.
- `ps09`: `{PLAYER}'s PC` Mailbox lifecycle: empty `"There's no MAIL here."`, writing &
          attaching `ORANGE_MAIL` via Easy Chat, sending Mail from Party to PC Mailbox,
          and Mailbox `READ`, `GIVE`, and `MOVE TO BAG` (message erased, stationery returned).
- `ps10`: `PROF. OAK's PC` Pokédex evaluation (`YES` rating flow) and `HALL OF FAME` PC
          (`HandleInput`, team/mon inspection, and clean logoff to `"overworld"`).

Usage:
    python3 firered/scripts/pc_storage_regression.py --list
    python3 firered/scripts/pc_storage_regression.py [--only ps01,ps05] [--artifacts DIR]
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
from frlg import FIELD_MOVES, Game, ensure_binary, new_run_dir, pocket_of, require  # noqa: E402
from save_builder import SaveBuilder  # noqa: E402

CASES: list[tuple[str, str, Callable]] = []
ARTIFACTS_DIR: Path | None = None


def case(cid: str, desc: str):
    def deco(fn: Callable):
        CASES.append((cid, desc, fn))
        return fn
    return deco


def _boot_builder(sb: SaveBuilder, *, prefix: str = "frlg-ps-", automatic_repels: bool = True) -> tuple[Game, Path]:
    work = new_run_dir(prefix)
    sav = work / "save.json"
    sb.write(sav)
    g = Game(save_path=sav, cwd=work, automatic_repels=automatic_repels)
    g.wait("control_ready", 400)
    return g, work


def _cleanup_game_dirs(g: Game | None):
    if g is None:
        return
    for d in getattr(g, "previous_run_dirs", []) or []:
        shutil.rmtree(d, ignore_errors=True)
    if getattr(g, "run_dir", None):
        shutil.rmtree(g.run_dir, ignore_errors=True)


def _close(g: Game | None, work: Path, cid: str | None = None):
    try:
        if g is not None:
            if cid and ARTIFACTS_DIR is not None:
                ARTIFACTS_DIR.mkdir(parents=True, exist_ok=True)
                g.cmd(cmd="capture_frame", path=str((ARTIFACTS_DIR / f"{cid}.png").resolve()))
            g.close()
            _cleanup_game_dirs(g)
    finally:
        shutil.rmtree(work, ignore_errors=True)


def _items_in_pocket(pocket_name: str, limit: int) -> list[str]:
    rows = json.loads((ROOT / "assets" / "items.json").read_text())
    out = []
    for r in rows:
        name = r.get("name")
        if (
            name
            and name != "NONE"
            and not r.get("studio_retired")
            and r.get("pocket") == pocket_name
            and not name.endswith("_MAIL")
        ):
            out.append(name)
            if len(out) >= limit:
                break
    require(len(out) == limit, f"expected {limit} items in pocket {pocket_name}, got {len(out)}")
    return out


def _pc_item_count(g: Game, item: str) -> int:
    for row in g.st().get("pc_items") or []:
        name, _, n = row.rpartition("x")
        if name == item:
            return int(n)
    return 0


def _wait_for(g: Game, predicate: Callable[[dict], bool], label: str, frames: int = 1600) -> dict:
    for _ in range(max(1, frames // 4)):
        st = g.st()
        if predicate(st):
            return st
        g.step(4)
    st = g.st()
    raise AssertionError(f"timed out waiting for {label}: mode={st.get('mode')} pc_page={st.get('pc_page')} "
                         f"mchoice={st.get('mchoice')} pc_storage={(st.get('pc_storage') or {}).get('task')} "
                         f"mailbox={st.get('mailbox_native')}")


# ── Center PC Selector (`EventScript_PC` / `mchoice`) Helpers ───────────────

def _field_ack_ready(st: dict) -> bool:
    inter = st.get("field_interaction") or {}
    dlg = inter.get("dialogue") or {}
    owner = st.get("native_field_message") or {}
    printer = owner.get("printer") or {}
    return bool(
        (printer.get("waiting_new_ab") and owner.get("script_owner"))
        or inter.get("terminal_button")
        or dlg.get("ack_ready")
        or st.get("dready")
        or st.get("pc_msg")
    )


def _record_field_text(st: dict, seen: list[str]):
    owner = st.get("native_field_message") or {}
    printer = owner.get("printer") or {}
    if owner.get("script_owner") and printer.get("raw") is not None:
        txt = decode_field_text(printer["raw"]).strip()
        if txt and (not seen or seen[-1] != txt):
            seen.append(txt)
    elif st.get("dtext"):
        txt = " ".join(st["dtext"]).strip()
        if txt and (not seen or seen[-1] != txt):
            seen.append(txt)
    elif st.get("pc_msg"):
        txt = str(st["pc_msg"]).strip()
        if txt and (not seen or seen[-1] != txt):
            seen.append(txt)


def wait_pc_selector(g: Game, *, max_steps: int = 800) -> tuple[dict, str]:
    """Advance terminal boot/return text until top-level PC `mchoice` is ready."""
    seen: list[str] = []
    for _ in range(max_steps):
        st = g.st()
        _record_field_text(st, seen)
        if st.get("mchoice") is not None and st["mchoice"].get("items") != ["YES", "NO"]:
            return st["mchoice"], " ".join(seen)
        if st.get("pc_hof_return_wait") or st.get("pc_select"):
            return {"cursor": st.get("pc_cursor", 0), "rows": 0, "items": []}, " ".join(seen)
        if _field_ack_ready(st):
            g.tap("a", gap=2)
        else:
            g.step(2)
    raise AssertionError(f"PC selector mchoice never opened; seen={seen}, state={g.st()}")


def open_center_pc(g: Game, terminal: tuple[int, int] = (11, 1)) -> tuple[dict, str]:
    """Walk to `(terminal[0], terminal[1] + 1)`, face `up`, press `A`, and wait for `mchoice`."""
    g.nav_to(terminal[0], terminal[1] + 1)
    g.face("up")
    g.tap("a", gap=2)
    return wait_pc_selector(g)


def choose_pc_selector_row(g: Game, target: int | str):
    """Move cursor on top-level `mchoice` to `target` (index or label) and press `A`."""
    mc = g.st().get("mchoice")
    require(mc is not None, f"expected mchoice open, got {g.st()}")
    items = mc.get("items") or []
    idx = items.index(target) if isinstance(target, str) else int(target)
    require(0 <= idx < len(items), f"row {target!r} out of range for {items}")
    for _ in range(20):
        cur = int(g.st()["mchoice"]["cursor"])
        if cur == idx:
            g.tap("a", gap=2)
            return
        g.tap("down" if cur < idx else "up", gap=2)
    raise AssertionError(f"failed to move mchoice cursor to {idx}: {g.st().get('mchoice')}")


def logoff_center_pc(g: Game, *, use_menu_row: bool = False):
    """Exit top-level PC selector back to unlocked `overworld`."""
    st = g.st()
    if use_menu_row and st.get("mchoice"):
        choose_pc_selector_row(g, "LOG OFF")
    else:
        g.tap("b", gap=4)
    _wait_for(
        g,
        lambda s: s["mode"] == "overworld" and not any(s.get(k) for k in ("script", "locked", "locked_all", "mchoice")),
        "overworld after PC logoff",
    )


# ── Pokémon Storage System (`StorageRuntime`) Helpers ───────────────────────

def idle_storage(g: Game, frames: int = 1600) -> dict:
    st = _wait_for(
        g,
        lambda s: (
            not s.get("pc_enter")
            and not s.get("pc_exit")
            and (s.get("pc_storage") or {}).get("task") == "Main"
            and not s["pc_storage"].get("steps")
            and not s["pc_storage"].get("box_scroll")
        ),
        "idle pc_storage",
        frames=frames,
    )
    return st["pc_storage"]


def open_storage_root(g: Game, terminal: tuple[int, int] = (11, 1)):
    """From overworld or `mchoice`, open `SOMEONE'S / BILL'S PC` root (`pc_page == 0`)."""
    st = g.st()
    if st["mode"] == "overworld" and not st.get("mchoice"):
        open_center_pc(g, terminal)
    if g.st().get("mchoice"):
        choose_pc_selector_row(g, 0)
    for _ in range(600):
        st = g.st()
        if st["mode"] == "pc" and st.get("pc_page") == 0 and not st.get("pc_select") and not st.get("pc_msg"):
            return
        if _field_ack_ready(st):
            g.tap("a", gap=2)
        else:
            g.step(2)
    raise AssertionError(f"PC storage root menu did not open: {g.st()}")


def enter_storage_option(g: Game, option: int, terminal: tuple[int, int] = (11, 1)) -> dict:
    """Open `StorageRuntime` in `option` (`0`=WITHDRAW, `1`=DEPOSIT, `2`=MOVE POKéMON, `3`=MOVE ITEMS)."""
    require(option in (0, 1, 2, 3), f"invalid storage option {option}")
    st = g.st()
    if not (st["mode"] == "pc" and st.get("pc_page") == 0 and not st.get("pc_select")):
        open_storage_root(g, terminal)
    for _ in range(15):
        st = g.st()
        cur = int(st.get("pc_cursor", 0))
        if cur == option:
            g.tap("a", gap=2)
            break
        g.tap("down" if cur < option else "up", gap=2)
    else:
        raise AssertionError(f"pc_cursor did not reach {option}: {g.st()}")
    return idle_storage(g)


def exit_storage_to_root(g: Game):
    """Leave `StorageRuntime` via `B -> Continue BOX operations? NO` back to `pc_page == 0`."""
    idle_storage(g)
    g.tap("b", gap=3)
    ps = _wait_for(
        g,
        lambda s: (s.get("pc_storage") or {}).get("task") == "Exit(false, 2)",
        "Continue BOX operations prompt",
    )["pc_storage"]
    if ps["choice"] != 1:
        g.tap("down", gap=2)
    g.tap("a", gap=3)
    _wait_for(
        g,
        lambda s: s["mode"] == "pc" and s.get("pc_page") == 0 and not s.get("pc_exit") and not s.get("pc_storage"),
        "storage root menu after exit",
    )


def close_storage_all(g: Game):
    """Close `StorageRuntime` -> `pc_page == 0` -> `mchoice` -> `overworld`."""
    if g.st().get("pc_storage"):
        exit_storage_to_root(g)
    if g.st()["mode"] == "pc" and g.st().get("pc_page") == 0:
        g.tap("b", gap=3)
    wait_pc_selector(g)
    logoff_center_pc(g)


def storage_popup_action(g: Game, action_id: int, expected_msg: str | None = None):
    """Press `A` on the current storage cell, verify popup/message, and select `action_id`."""
    idle_storage(g)
    g.tap("a", gap=2)
    ps = _wait_for(
        g,
        lambda s: (s.get("pc_storage") or {}).get("task") == "Selected(2)"
        and (s.get("pc_storage") or {}).get("popup") is not None,
        f"storage popup for action {action_id}",
    )["pc_storage"]
    if expected_msg is not None:
        require(expected_msg in ps["message"], f"expected {expected_msg!r} in popup message, got {ps['message']!r}")
    rows = ps["popup"]["rows"]
    require(action_id in rows, f"action_id {action_id} not in popup rows {rows} (msg={ps['message']!r})")
    for _ in range(12):
        popup = g.st()["pc_storage"]["popup"]
        if popup["rows"][popup["cursor"]] == action_id:
            g.tap("a", gap=2)
            return
        g.tap("down", gap=2)
    raise AssertionError(f"popup cursor never reached {action_id}: {g.st()['pc_storage']['popup']}")


def ack_storage_error(g: Game, expected_substr: str) -> str:
    """Verify `Task::Error` displays `expected_substr`, then dismiss it back to `Main`."""
    ps = _wait_for(
        g,
        lambda s: str((s.get("pc_storage") or {}).get("task", "")).startswith("Error(")
        and bool((s.get("pc_storage") or {}).get("message")),
        f"storage error {expected_substr!r}",
    )["pc_storage"]
    msg = ps["message"]
    require(expected_substr in msg, f"expected storage refusal {expected_substr!r}, got {msg!r}")
    # Step one frame if Error(0..4) hasn't transitioned to Error(6) yet
    _wait_for(g, lambda s: (s.get("pc_storage") or {}).get("task") in ("Error(5)", "Error(6)"), "Error ack state")
    g.tap("a", gap=2)
    idle_storage(g)
    return msg


def select_party_slot(g: Game, party_slot: int):
    """Move storage cursor within `area == 1` (Party panel) onto `party_slot` (`0..6`)."""
    for _ in range(12):
        ps = idle_storage(g)
        require(ps["area"] == 1, f"expected party panel area==1, got {ps}")
        cur = int(ps["slot"])
        if cur == party_slot:
            return
        g.tap("down" if cur < party_slot else "up", gap=2)
    raise AssertionError(f"party cursor did not reach {party_slot}: {g.st()['pc_storage']}")


def scroll_to_box(g: Game, box_id: int, *, prefer_dir: str = "right"):
    """Scroll storage view to `box_id` (`0..13`) via `area == 2` title bar."""
    ps = idle_storage(g)
    if g.st()["pc"][1] == box_id and ps["area"] == 2:
        return
    if ps["area"] == 0:
        g.tap("start", gap=2)
        idle_storage(g)
    elif ps["area"] == 3:
        g.tap("down", gap=2)
        idle_storage(g)
    for _ in range(16):
        ps = idle_storage(g)
        require(ps["area"] == 2, f"expected box title area==2, got {ps}")
        if g.st()["pc"][1] == box_id:
            return
        g.tap(prefer_dir, gap=2)
    raise AssertionError(f"failed to scroll to box {box_id}, at {g.st()['pc']}")


def select_box_slot(g: Game, box_id: int, slot: int):
    """Navigate storage cursor to `(box_id, slot)` in `area == 0` (6x5 grid `0..29`)."""
    ps = idle_storage(g)
    if g.st()["pc"][1] != box_id:
        scroll_to_box(g, box_id)
        ps = idle_storage(g)
    if ps["area"] == 3:
        g.tap("down", gap=2)
        ps = idle_storage(g)
    if ps["area"] == 2:
        g.tap("down", gap=2)
        ps = idle_storage(g)
    for _ in range(20):
        ps = idle_storage(g)
        require(ps["area"] == 0, f"expected box grid area==0, got {ps}")
        cur = int(ps["slot"])
        if cur == slot:
            return
        if cur // 6 != slot // 6:
            g.tap("down" if cur // 6 < slot // 6 else "up", gap=2)
        else:
            g.tap("right" if cur % 6 < slot % 6 else "left", gap=2)
    raise AssertionError(f"box cursor did not reach slot {slot}: {g.st()['pc_storage']}")


# ── `{PLAYER}'s PC` & Bedroom PC (`mailbox_native` + `pc_page` 2..5) Helpers ─

def wait_player_pc_top(g: Game, *, max_steps: int = 600) -> dict:
    """Wait until `mailbox_native` reaches `Task_TopMenuHandleInput`."""
    for _ in range(max_steps):
        st = g.st()
        mb = st.get("mailbox_native") or {}
        ctrl = mb.get("controller") or {}
        msg = mb.get("message") or {}
        if mb.get("phase") == "Field" and ctrl.get("task") == "Task_TopMenuHandleInput" and not msg.get("active"):
            return mb
        if msg.get("waiting_new_ab"):
            g.tap("a", gap=2)
        elif _field_ack_ready(st):
            g.tap("a", gap=2)
        else:
            g.step(2)
    raise AssertionError(f"Player/Bedroom PC never reached TopInput: {g.st()}")


def open_bedroom_pc(g: Game) -> dict:
    """At `PalletTown_PlayersHouse_2F`, walk to `(1, 2)`, face `up`, press `A`, and open Bedroom PC."""
    g.nav_to(1, 2)
    g.face("up")
    g.tap("a", gap=2)
    return wait_player_pc_top(g)


def open_center_players_pc(g: Game, terminal: tuple[int, int] = (11, 1)) -> dict:
    """At a Pokémon Center 1F, open top-level PC selector -> row 1 (`{PLAYER}'s PC`)."""
    if not g.st().get("mchoice"):
        open_center_pc(g, terminal)
    choose_pc_selector_row(g, 1)
    return wait_player_pc_top(g)


def player_pc_select_top_row(g: Game, row: int):
    """Select `0` (`ITEM STORAGE`), `1` (`MAILBOX`), or `2` (`TURN OFF` / `LOG OFF`) on `TopInput`."""
    require(row in (0, 1, 2), f"invalid Player PC top row {row}")
    wait_player_pc_top(g)
    for _ in range(10):
        mb = g.st()["mailbox_native"]
        cur = int(mb["controller"]["menu_cursor"])
        if cur == row:
            g.tap("a", gap=2)
            return
        g.tap("down" if cur < row else "up", gap=2)
    raise AssertionError(f"Player PC top cursor never reached {row}")


def open_pc_item_submenu(g: Game):
    """From `TopInput`, select `ITEM STORAGE` (`row=0`) and wait for `pc_page == 2`."""
    player_pc_select_top_row(g, 0)
    _wait_for(g, lambda s: s["mode"] == "pc" and s.get("pc_page") == 2, "Item Storage submenu (pc_page==2)")


def pc_item_move_cursor(g: Game, page: int, target_row: int):
    for _ in range(80):
        st = g.st()
        require(st.get("pc_page") == page, f"expected pc_page=={page}, got {st.get('pc_page')}")
        cur = int(st.get("pc_cursor", 0))
        if cur == target_row:
            return
        g.tap("down" if cur < target_row else "up", gap=2)
    raise AssertionError(f"pc_cursor did not reach {target_row} on page {page}")


def pc_item_choose_qty(g: Game, want_qty: int):
    """Steer `st['pc_qty']` (`[name, max, qty]`) using `RIGHT` (+10) / `UP` (+1) and press `A`."""
    _wait_for(g, lambda s: s.get("pc_qty") is not None, "PC item quantity prompt")
    for _ in range(120):
        q = g.st().get("pc_qty")
        require(q is not None, "pc_qty disappeared before confirmation")
        _, max_q, cur_q = q[0], int(q[1]), int(q[2])
        require(1 <= want_qty <= max_q, f"want_qty {want_qty} out of range 1..{max_q}")
        if cur_q == want_qty:
            g.tap("a", gap=2)
            _wait_for(g, lambda s: s.get("pc_qty") is None, "PC item quantity commit")
            return
        if want_qty - cur_q >= 10:
            g.tap("right", gap=2)
        elif cur_q < want_qty:
            g.tap("up", gap=2)
        else:
            g.tap("down", gap=2)
    raise AssertionError(f"failed to reach quantity {want_qty}: {g.st().get('pc_qty')}")


def close_player_pc_to_overworld(g: Game, *, is_bedroom: bool):
    """Back out from any `pc_page` / `TopInput` all the way to `overworld`."""
    for _ in range(20):
        st = g.st()
        if st["mode"] == "pc" and st.get("pc_page") in (3, 4, 5):
            g.tap("b", gap=3)
            continue
        if st["mode"] == "pc" and st.get("pc_page") == 2:
            g.tap("b", gap=3)
            continue
        break
    wait_player_pc_top(g)
    g.tap("b", gap=4)
    if is_bedroom:
        _wait_for(
            g,
            lambda s: s["mode"] == "overworld" and not s.get("mailbox_native") and not s.get("script") and not s.get("locked"),
            "bedroom overworld return",
        )
    else:
        wait_pc_selector(g)
        logoff_center_pc(g)


# ── Field Bag & Party Mail Helpers (`ps09`) ─────────────────────────────────

def _open_field_bag_ready(g: Game) -> dict:
    for _ in range(180):
        st = g.st()
        host = st.get("native_party_bag_parent") or {}
        field = host.get("field_bag") or {}
        if field.get("stage") == "Active" and host.get("callback") == "RunBag" and host.get("task") == "BagInput" and host.get("ready"):
            return host
        if host:
            g.step(4)
            continue
        menu = st.get("menu") or {}
        if not menu:
            g.tap("start", gap=6)
            continue
        if menu.get("entry") or menu.get("locked"):
            g.step(4)
            continue
        if menu.get("state") == "root":
            g.menu_action_to("BAG")
            g.tap("a", gap=4)
            continue
        g.step(4)
    raise AssertionError(f"FieldBag never became ready: {g.st()}")


def _close_menus_to_overworld(g: Game):
    for _ in range(240):
        st = g.st()
        host = st.get("native_party_bag_parent") or {}
        if st["mode"] == "overworld" and not st.get("menu") and not host and not st.get("locked"):
            return
        if st["mode"] == "dialog":
            g.interact()
            continue
        if host.get("task") == "BagWaitMessage" or (host.get("field_bag") or {}).get("panel") == "Message":
            g.tap("a", gap=3)
            continue
        g.tap("b", gap=4)
    raise AssertionError(f"failed to close menus to overworld: {g.st()}")


def attach_and_write_mail_from_bag(g: Game, mail_item: str, party_slot: int):
    """Give `mail_item` from `START -> BAG -> GIVE` to `party[party_slot]` and write a word in Easy Chat."""
    _open_field_bag_ready(g)
    p_id = pocket_of(mail_item)
    native_pocket = {0: 0, 4: 1, 1: 2}[p_id]
    for _ in range(20):
        host = _open_field_bag_ready(g)
        cur_p = int(host["bag_pocket"])
        if cur_p == native_pocket:
            break
        g.tap("right" if cur_p < native_pocket else "left", gap=4)
    rows = [r.rpartition("x")[0] for r in g.st()["bag"] if pocket_of(r.rpartition("x")[0]) == p_id]
    require(mail_item in rows, f"{mail_item} missing from Bag ITEMS: {rows}")
    target_row = rows.index(mail_item)
    for _ in range(80):
        host = _open_field_bag_ready(g)
        cur_row = int(host["bag_row"][native_pocket]) + int(host["bag_scroll"][native_pocket])
        if cur_row == target_row:
            break
        g.tap("down" if cur_row < target_row else "up", gap=3)
    g.tap("a", gap=3)
    _wait_for(g, lambda s: ((s.get("native_party_bag_parent") or {}).get("field_bag") or {}).get("panel") == "Context", "Bag Context")
    for _ in range(20):
        field = g.st()["native_party_bag_parent"]["field_bag"]
        choices = field.get("choices") or []
        want = choices.index("GIVE")
        cur = int(field.get("cursor") or 0)
        if cur == want:
            g.tap("a", gap=3)
            break
        g.tap("down" if cur < want else "up", gap=2)

    # Pick party_slot in RunParty -> opens Easy Chat (`st["chat"]`)
    for _ in range(240):
        st = g.st()
        if st.get("chat"):
            break
        host = st.get("native_party_bag_parent") or {}
        if host.get("callback") == "RunParty" and host.get("ready"):
            cur = int(((st.get("menu") or {}).get("party_cursor")) or 0)
            if cur == party_slot:
                g.tap("a", gap=3)
            elif cur == 0 and party_slot > 0:
                g.tap("right", gap=2)
            else:
                g.tap("down" if cur < party_slot else "up", gap=2)
        else:
            g.step(4)
    else:
        raise AssertionError(f"Easy Chat never opened when giving {mail_item}: {g.st()}")

    # Easy Chat: wait for native `ready_for_input` at every stage transition!
    def _wait_ec_ready(expected_stage: str | None = None) -> dict:
        st_ec = _wait_for(
            g,
            lambda s: (s.get("easy_chat_native") or {}).get("ready_for_input") is True
            and (expected_stage is None or (s.get("easy_chat_native") or {}).get("stage") == expected_stage),
            f"Easy Chat ready ({expected_stage})",
        )
        return st_ec["easy_chat_native"]

    _wait_ec_ready("Field")
    g.tap("a", gap=4)  # Field -> Group
    _wait_ec_ready("Group")
    g.tap("a", gap=4)  # Group -> Word list (group 0 POKEMON has caught PIKACHU/EEVEE)
    _wait_ec_ready("Word")
    chosen_word = (g.st().get("chat") or {}).get("word")
    require(bool(chosen_word), f"expected non-empty Easy Chat word: {g.st().get('chat')}")
    g.tap("a", gap=4)  # Place word into field 0 -> returns to Field
    _wait_ec_ready("Field")
    require((g.st().get("chat") or {}).get("fields", [None])[0] is not None,
            f"Easy Chat field 0 was not filled: {g.st().get('chat')}")
    g.tap("start", gap=4)  # Opens "The MAIL message is as shown. Okay?" Yes/No directly
    _wait_for(
        g,
        lambda s: (s.get("easy_chat_native") or {}).get("ready_for_input") is True
        and (s.get("easy_chat_native") or {}).get("yes_no") is not None,
        "Easy Chat confirm Yes/No",
    )
    g.tap("a", gap=4)  # Confirm YES
    _wait_for(g, lambda s: s.get("chat") is None, "Easy Chat closed")

    # Wait out any post-write message ("... is now holding ORANGE MAIL!" / Bag return)
    for _ in range(180):
        st = g.st()
        p_item = st.get("party_item_native") or {}
        host = st.get("native_party_bag_parent") or {}
        if p_item:
            msg = p_item.get("message") or {}
            if not p_item.get("helper_live") or msg.get("waiting_new_ab"):
                g.tap("a", gap=2)
            else:
                g.step(3)
            continue
        if ((host.get("field_bag") or {}).get("stage") == "Active" and host.get("ready")) or (
            st["mode"] == "menu" and (st.get("menu") or {}).get("state") in ("bag", "party", "root")
        ):
            break
        g.step(4)
    _close_menus_to_overworld(g)
    require(g.st()["party"][party_slot]["item"] == mail_item, f"party[{party_slot}] did not equip {mail_item}")


def send_party_mail_to_pc(g: Game, party_slot: int):
    """Open `START -> POKéMON -> party[party_slot] -> MAIL -> TAKE` and answer `YES` to send to PC."""
    phase = "open"
    for _ in range(360):
        st = g.st()
        pmail = st.get("party_mail_native")
        if pmail:
            phase = "mail_take"
            msg = pmail.get("message") or {}
            if pmail.get("yesno_visible"):
                # Cursor 0 is YES ("Send the removed MAIL to your PC?")
                require(pmail.get("cursor") == 0, f"expected YES cursor=0, got {pmail}")
                g.tap("a", gap=3)
            elif msg.get("waiting_new_ab") or (not pmail.get("helper_live") and pmail.get("task") == "Task_ReturnToChooseMonAfterText"):
                g.tap("a", gap=3)
            else:
                g.step(3)
            continue

        menu = st.get("menu") or {}
        if phase == "mail_take" and menu.get("state") == "party":
            break
        if menu.get("entry") or menu.get("locked"):
            g.step(4)
            continue
        if not menu:
            g.tap("start", gap=6)
            continue
        mstate = menu.get("state")
        if mstate == "root":
            pok_row = next(r for r in (menu.get("root_items") or []) if r.startswith("POK") and "DEX" not in r)
            g.menu_action_to(pok_row)
            g.tap("a", gap=4)
            continue
        if mstate == "party":
            cur = int(menu.get("party_cursor") or 0)
            if cur == party_slot:
                g.tap("a", gap=3)
                phase = "mon_sub"
            elif cur == 0 and party_slot > 0:
                g.tap("right", gap=2)
            else:
                g.tap("down" if cur < party_slot else "up", gap=2)
            continue
        if mstate == "other":
            if phase == "mon_sub":
                n_fm = sum(1 for mv in st["party"][party_slot]["moves"] if mv in FIELD_MOVES)
                mail_idx = 1 + n_fm + (1 if len(st["party"]) > 1 else 0)
                sub_cur = int(menu.get("sub_cursor") or 0)
                if sub_cur == mail_idx:
                    g.tap("a", gap=3)
                    phase = "mail_sub"
                else:
                    g.tap("down" if sub_cur < mail_idx else "up", gap=2)
            elif phase == "mail_sub":
                # MailMenu starts at row 0 ("READ"); 1 DOWN selects row 1 ("TAKE")
                g.tap("down", gap=2)
                g.tap("a", gap=3)
                phase = "mail_take"
            continue
        g.step(3)
    _close_menus_to_overworld(g)
    require(g.st()["party"][party_slot]["item"] is None, f"MAIL was not removed from party[{party_slot}]")


# ── Cases ps01 .. ps10 ──────────────────────────────────────────────────────

@case("ps01-pc-selector-someones-vs-bills-pc-and-logoff", "`SOMEONE'S PC` vs `BILL'S PC` (`FLAG_SYS_NOT_SOMEONES_PC`) & `B` / `LOG OFF` clean exit")
def ps01_pc_selector_someones_vs_bills_pc_and_logoff():
    # 1. Before meeting Bill (`FLAG_SYS_NOT_SOMEONES_PC` unset, `FLAG_SYS_POKEDEX_GET` unset):
    #    row 0 is "SOMEONE'S PC", B cancels cleanly to overworld.
    sb1 = SaveBuilder()
    sb1.position("ViridianCity_PokemonCenter_1F", 11, 2)
    sb1.party_add("PIKACHU", 15, moves=["THUNDER_SHOCK"])
    sb1.flag("FLAG_SYS_POKEDEX_GET", False)
    sb1.flag("FLAG_SYS_NOT_SOMEONES_PC", False)
    g1, work1 = _boot_builder(sb1)
    try:
        mc1, boot_txt1 = open_center_pc(g1)
        require("booted up the PC" in boot_txt1, f"missing PC boot text: {boot_txt1!r}")
        require(mc1["items"] == ["SOMEONE'S PC", "RED's PC", "LOG OFF"],
                f"unexpected pre-Bill PC rows: {mc1}")
        logoff_center_pc(g1, use_menu_row=False)
        require(g1.st()["mode"] == "overworld", "expected overworld after B cancel")
    finally:
        g1.close()
        _cleanup_game_dirs(g1)
        shutil.rmtree(work1, ignore_errors=True)

    # 2. After meeting Bill (`FLAG_SYS_NOT_SOMEONES_PC` & `FLAG_SYS_POKEDEX_GET` set):
    #    row 0 switches to "BILL'S PC", row 2 adds "PROF. OAK's PC", LOG OFF exits cleanly.
    sb2 = SaveBuilder()
    sb2.position("ViridianCity_PokemonCenter_1F", 11, 2)
    sb2.party_add("PIKACHU", 20, moves=["THUNDERBOLT"])
    sb2.flag("FLAG_SYS_POKEDEX_GET", True)
    sb2.flag("FLAG_SYS_NOT_SOMEONES_PC", True)
    g2, work2 = _boot_builder(sb2)
    try:
        mc2, _ = open_center_pc(g2)
        require(mc2["items"] == ["BILL'S PC", "RED's PC", "PROF. OAK's PC", "LOG OFF"],
                f"unexpected post-Bill PC rows: {mc2}")
        logoff_center_pc(g2, use_menu_row=True)
        require(g2.st()["mode"] == "overworld", "expected overworld after LOG OFF selection")
    finally:
        _close(g2, work2, "ps01")


@case("ps02-deposit-across-boxes-withdraw-and-box-heal", "Deposit damaged/poisoned/0-PP mon into `BOX 2`, withdraw back, & verify full HP/status/PP restoration")
def ps02_deposit_across_boxes_withdraw_and_box_heal():
    sb = SaveBuilder()
    sb.position("ViridianCity_PokemonCenter_1F", 11, 2)
    sb.flag("FLAG_SYS_NOT_SOMEONES_PC", True)
    sb.party_add("PIKACHU", 30, moves=["THUNDERBOLT"])
    sb.party_add("CHARIZARD", 50, hp=1, status="Poison", moves=["FLAMETHROWER", "WING_ATTACK"], pp=[0, 0])
    g, work = _boot_builder(sb)
    try:
        before_mon = g.st()["party"][1]
        require(
            before_mon["hp"] == 1 and before_mon["status"] == "Poison" and before_mon["pp"] == [0, 0],
            f"unexpected pre-deposit CHARIZARD state: {before_mon}",
        )

        # Open DEPOSIT POKéMON (option 1) and store CHARIZARD into BOX 2 (box_id=1)
        enter_storage_option(g, 1)
        select_party_slot(g, 1)
        storage_popup_action(g, 1, "CHARIZARD")  # 1 = Store
        _wait_for(g, lambda s: (s.get("pc_storage") or {}).get("chooser") is not None, "deposit box chooser")
        for _ in range(15):
            ch = g.st()["pc_storage"]["chooser"]
            if ch["selected_box"] == 1:
                g.tap("a", gap=2)
                break
            g.tap("right", gap=2)
        else:
            raise AssertionError("chooser never reached BOX 2 (index 1)")
        idle_storage(g)
        require(len(g.st()["party"]) == 1 and g.st()["boxed"][1] == 1,
                f"deposit into BOX 2 did not commit: party={g.st()['party']} boxed={g.st()['boxed']}")

        # Switch to WITHDRAW POKéMON (option 0) and withdraw CHARIZARD from BOX 2 slot 0
        exit_storage_to_root(g)
        enter_storage_option(g, 0)
        select_box_slot(g, 1, 0)
        storage_popup_action(g, 2, "CHARIZARD")  # 2 = Withdraw
        idle_storage(g)
        close_storage_all(g)

        st = g.st()
        require(len(st["party"]) == 2 and st["boxed"][1] == 0,
                f"withdraw from BOX 2 did not commit: party={st['party']} boxed={st['boxed']}")
        healed = st["party"][1]
        require(
            healed["sp"] == "CHARIZARD"
            and healed["hp"] == healed["max"]
            and healed["hp"] > 100
            and healed["status"] == "None"
            and healed["pp"] == [15, 35],
            f"PC box round-trip must restore full HP, clear Poison, and refill PP: {healed}",
        )
    finally:
        _close(g, work, "ps02")


@case("ps03-move-pokemon-grab-place-shift-box-scroll-and-box-menu", "`MOVE POKéMON` grab/place/shift, `BOX 1`..`BOX 14` wrap scroll, `BoxMenu` (`JUMP`/`WALLPAPER`), & `PARTY PKMN` toggle")
def ps03_move_pokemon_grab_place_shift_box_scroll_and_box_menu():
    sb = SaveBuilder()
    sb.position("ViridianCity_PokemonCenter_1F", 11, 2)
    sb.flag("FLAG_SYS_NOT_SOMEONES_PC", True)
    sb.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    sb.party_add("EEVEE", 20, moves=["TACKLE"])
    sb.pc_box_add(0, "BULBASAUR", 15, moves=["VINE_WHIP"])
    sb.pc_box_add(2, "SQUIRTLE", 15, moves=["WATER_GUN"])
    g, work = _boot_builder(sb)
    try:
        enter_storage_option(g, 2)  # MOVE POKéMON

        # 1. Pick up BULBASAUR from BOX 1 (box 0, slot 0)
        select_box_slot(g, 0, 0)
        storage_popup_action(g, 3, "BULBASAUR")  # 3 = Move (grab)
        ps = idle_storage(g)
        require((ps.get("held") or {}).get("species") == "BULBASAUR" and g.st()["boxed"][0] == 0,
                f"Move should hold BULBASAUR in hand: {ps.get('held')}")

        # 2. Scroll across boxes via START -> Title row:
        #    BOX 1 (0) -> BOX 3 (2) -> wrap left to BOX 14 (13) -> wrap right to BOX 1 (0) -> BOX 3 (2)
        scroll_to_box(g, 2, prefer_dir="right")
        require(g.st()["pc"][1] == 2, f"expected BOX 3 (2), got {g.st()['pc']}")
        scroll_to_box(g, 13, prefer_dir="left")
        require(g.st()["pc"][1] == 13, f"expected wrap to BOX 14 (13), got {g.st()['pc']}")
        g.tap("right", gap=2)
        idle_storage(g)
        require(g.st()["pc"][1] == 0, f"expected wrap BOX 14 -> BOX 1 (0), got {g.st()['pc']}")
        scroll_to_box(g, 2, prefer_dir="right")

        # 3. Place BULBASAUR in BOX 3 slot 7 (row 1, col 1)
        select_box_slot(g, 2, 7)
        storage_popup_action(g, 5, "BULBASAUR")  # 5 = Place
        ps = idle_storage(g)
        require(ps.get("held") is None and g.st()["boxed"][2] == 2,
                f"Place into BOX 3 slot 7 failed: held={ps.get('held')} boxed={g.st()['boxed']}")

        # 4. Grab BULBASAUR from slot 7, Shift-swap with SQUIRTLE at slot 0, then Place SQUIRTLE at slot 7
        storage_popup_action(g, 3, "BULBASAUR")
        idle_storage(g)
        select_box_slot(g, 2, 0)
        storage_popup_action(g, 4)  # 4 = Shift
        ps = idle_storage(g)
        require((ps.get("held") or {}).get("species") == "SQUIRTLE",
                f"Shift must swap SQUIRTLE into hand: {ps.get('held')}")
        select_box_slot(g, 2, 7)
        storage_popup_action(g, 5, "SQUIRTLE")
        ps = idle_storage(g)
        require(ps.get("held") is None, "hand must be empty after placing SQUIRTLE")

        # 5. BoxMenu on Title row: JUMP from BOX 3 -> BOX 1, and change WALLPAPER
        g.tap("start", gap=2)
        ps = idle_storage(g)
        require(ps["area"] == 2, f"expected Title area==2 after START, got {ps}")
        g.tap("a", gap=2)  # Open BoxMenu: JUMP (0), WALLPAPER (1), NAME (2), CANCEL (3)
        _wait_for(g, lambda s: str((s.get("pc_storage") or {}).get("task", "")).startswith("BoxMenu("), "BoxMenu")
        g.tap("a", gap=2)  # Choose JUMP (0)
        _wait_for(g, lambda s: (s.get("pc_storage") or {}).get("chooser") is not None, "Jump chooser")
        for _ in range(15):
            ch = g.st()["pc_storage"]["chooser"]
            if ch["selected_box"] == 0:
                g.tap("a", gap=2)
                break
            g.tap("left", gap=2)
        idle_storage(g)
        require(g.st()["pc"][1] == 0, f"BoxMenu JUMP should land on BOX 1 (0), got {g.st()['pc']}")

        # Change BOX 1 wallpaper via BoxMenu -> WALLPAPER (row 1)
        g.tap("a", gap=2)
        _wait_for(g, lambda s: str((s.get("pc_storage") or {}).get("task", "")).startswith("BoxMenu("), "BoxMenu wallpaper")
        g.tap("down", gap=2)
        g.tap("a", gap=2)
        _wait_for(g, lambda s: (s.get("pc_storage") or {}).get("task") == "Wallpaper", "Wallpaper menu")
        g.tap("a", gap=2)     # Theme group 0
        g.step(6)
        g.tap("down", gap=2)  # Pick theme wallpaper 1
        g.tap("a", gap=2)
        idle_storage(g)

        # 6. Toggle PARTY PKMN panel (`area == 2` -> `UP` -> `area == 3`, `slot == 0`)
        g.tap("up", gap=2)
        ps = idle_storage(g)
        require(ps["area"] == 3, f"expected Buttons area==3, got {ps}")
        if ps["slot"] != 0:
            g.tap("left", gap=2)
            ps = idle_storage(g)
        require(ps["slot"] == 0, f"expected PARTY PKMN button slot==0, got {ps}")
        g.tap("a", gap=2)
        ps = idle_storage(g)
        require(ps["area"] == 1 and ps["party_steps"] == 20,
                f"PARTY PKMN button must slide open party panel: {ps}")
        g.tap("b", gap=2)
        ps = idle_storage(g)
        require(ps["area"] == 0 and ps["party_steps"] == 0,
                f"B on open party panel must hide it back to box grid: {ps}")

        close_storage_all(g)
        g.save()
        saved = json.loads((work / "save.json").read_text())
        box3 = saved["pc_boxes"][2]
        positions = box3.get("slot_positions", list(range(len(box3["mons"]))))
        by_slot = {sl: m["species"] for sl, m in zip(positions, box3["mons"])}
        require(by_slot == {0: "BULBASAUR", 7: "SQUIRTLE"},
                f"expected BULBASAUR@0 and SQUIRTLE@7 in BOX 3, got {by_slot}")
        require(saved["pc_boxes"][0]["wallpaper"] != 0,
                f"expected BOX 1 wallpaper change to persist, got {saved['pc_boxes'][0]['wallpaper']}")
    finally:
        _close(g, work, "ps03")


@case("ps04-move-items-mode-take-give-switch-and-bag-return", "`MOVE ITEMS` mode: `Take` item, `Give` to boxed mon, `Switch` items, & `Bag` (`ItemToBag`) return")
def ps04_move_items_mode_take_give_switch_and_bag_return():
    sb = SaveBuilder()
    sb.position("ViridianCity_PokemonCenter_1F", 11, 2)
    sb.flag("FLAG_SYS_NOT_SOMEONES_PC", True)
    sb.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    sb.pc_box_add(0, "BULBASAUR", 15, held_item="LEFTOVERS", moves=["VINE_WHIP"])
    sb.pc_box_add(0, "CHARMANDER", 15, moves=["EMBER"])
    sb.pc_box_add(0, "SQUIRTLE", 15, held_item="MYSTIC_WATER", moves=["WATER_GUN"])
    g, work = _boot_builder(sb)
    try:
        require(g.bag_count("LEFTOVERS") == 0 and g.bag_count("MYSTIC_WATER") == 0, "items must start held in BOX 1")
        enter_storage_option(g, 3)  # MOVE ITEMS

        # 1. Take LEFTOVERS from BULBASAUR (slot 0)
        select_box_slot(g, 0, 0)
        storage_popup_action(g, 12, "LEFTOVERS")  # 12 = Take
        ps = idle_storage(g)
        require((ps.get("move_items") or {}).get("active_moving") is True,
                f"LEFTOVERS should be active_moving in cursor: {ps.get('move_items')}")

        # 2. Give LEFTOVERS to itemless CHARMANDER (slot 1)
        select_box_slot(g, 0, 1)
        storage_popup_action(g, 13, "LEFTOVERS")  # 13 = Give
        _wait_for(g, lambda s: "is now held." in ((s.get("pc_storage") or {}).get("message") or ""), "ItemIsHeld msg")
        g.tap("a", gap=2)
        ps = idle_storage(g)
        require((ps.get("move_items") or {}).get("active_moving") is False, "cursor should release item after Give")

        # 3. Take LEFTOVERS from CHARMANDER (slot 1) and Switch with SQUIRTLE's MYSTIC_WATER (slot 2)
        storage_popup_action(g, 12, "LEFTOVERS")
        idle_storage(g)
        select_box_slot(g, 0, 2)
        storage_popup_action(g, 15, "LEFTOVERS")  # 15 = Switch
        _wait_for(g, lambda s: "Changed to " in ((s.get("pc_storage") or {}).get("message") or ""), "ChangedToItem msg")
        g.tap("a", gap=2)
        ps = idle_storage(g)
        require((ps.get("move_items") or {}).get("active_moving") is True, "MYSTIC_WATER should now be moving")

        # 4. Give MYSTIC_WATER to BULBASAUR (slot 0), then return it to Bag via ItemToBag (action 16)
        select_box_slot(g, 0, 0)
        storage_popup_action(g, 13, "MYSTIC")
        _wait_for(g, lambda s: "is now held." in ((s.get("pc_storage") or {}).get("message") or ""), "ItemIsHeld 2")
        g.tap("a", gap=2)
        idle_storage(g)

        storage_popup_action(g, 16, "MYSTIC")  # 16 = Bag (ItemToBag)
        _wait_for(g, lambda s: "Placed item in the BAG." in ((s.get("pc_storage") or {}).get("message") or ""), "PlacedInBag")
        g.tap("a", gap=2)
        idle_storage(g)
        require(g.bag_count("MYSTIC_WATER") == 1, f"Bag must gain MYSTIC_WATER: {g.st()['bag']}")

        close_storage_all(g)
        g.save()
        saved = json.loads((work / "save.json").read_text())
        held_by_sp = {m["species"]: m["held_item"] for m in saved["pc_boxes"][0]["mons"]}
        require(
            held_by_sp == {"BULBASAUR": None, "CHARMANDER": None, "SQUIRTLE": "LEFTOVERS"},
            f"unexpected boxed held items after MOVE ITEMS flow: {held_by_sp}",
        )
    finally:
        _close(g, work, "ps04")


@case("ps05-safety-guards-last-healthy-mon-egg-and-mail-blocks", "Last healthy mon `Store`/`Release` guard (with Egg + `0 HP` mon), Egg deposit & release guard, & Mail deposit block")
def ps05_safety_guards_last_healthy_mon_egg_and_mail_blocks():
    # 1. 1 healthy mon + 1 Egg + 1 fainted (0 HP) mon + 1 boxed normal mon
    sb1 = SaveBuilder()
    sb1.position("ViridianCity_PokemonCenter_1F", 11, 2)
    sb1.flag("FLAG_SYS_NOT_SOMEONES_PC", True)
    sb1.party_add("PIKACHU", 25, moves=["THUNDER_SHOCK"])
    sb1.party_add("TOGEPI", 5, is_egg=True, egg_steps=10, moves=["CHARM"])
    sb1.party_add("PIDGEY", 10, hp=0, moves=["TACKLE"])
    sb1.pc_box_add(0, "RATTATA", 10, moves=["TACKLE"])
    g1, work1 = _boot_builder(sb1)
    try:
        enter_storage_option(g1, 1)  # DEPOSIT POKéMON

        # Sole healthy PIKACHU (slot 0) cannot be Stored or Released even with an Egg & fainted mon in party!
        select_party_slot(g1, 0)
        storage_popup_action(g1, 1, "PIKACHU")  # Store
        ack_storage_error(g1, "That's your last POKéMON!")
        require(len(g1.st()["party"]) == 3, "sole healthy mon Store must not shrink party")

        storage_popup_action(g1, 7, "PIKACHU")  # Release
        ack_storage_error(g1, "That's your last POKéMON!")
        require(len(g1.st()["party"]) == 3, "sole healthy mon Release must not shrink party")

        # Depositing the Egg (slot 1) into BOX 1 succeeds!
        select_party_slot(g1, 1)
        storage_popup_action(g1, 1, "EGG")
        _wait_for(g1, lambda s: (s.get("pc_storage") or {}).get("chooser") is not None, "Egg deposit chooser")
        g1.tap("a", gap=2)  # BOX 1
        idle_storage(g1)
        require(len(g1.st()["party"]) == 2 and g1.st()["boxed"][0] == 2,
                f"depositing Egg must succeed: party={g1.st()['party']} boxed={g1.st()['boxed']}")

        # Switch to WITHDRAW/MOVE to test boxed Egg release block vs normal mon release
        exit_storage_to_root(g1)
        enter_storage_option(g1, 2)

        # Boxed Egg at slot 1 refuses Release ("You can't release an EGG.")
        select_box_slot(g1, 0, 1)
        storage_popup_action(g1, 7, "EGG")
        ack_storage_error(g1, "You can't release an EGG.")
        require(g1.st()["boxed"][0] == 2, "Egg release refusal must preserve boxed Egg")

        # Normal boxed RATTATA at slot 0 releases cleanly upon YES confirmation
        select_box_slot(g1, 0, 0)
        storage_popup_action(g1, 7, "RATTATA")
        ps = _wait_for(g1, lambda s: (s.get("pc_storage") or {}).get("task") == "Release(1)", "Release Yes/No")["pc_storage"]
        require("Release this POKéMON?" in ps["message"], f"unexpected release prompt: {ps['message']!r}")
        if ps["choice"] != 0:
            g1.tap("up", gap=2)
        g1.tap("a", gap=2)
        _wait_for(g1, lambda s: "was released." in ((s.get("pc_storage") or {}).get("message") or ""), "was released msg")
        g1.tap("a", gap=2)
        _wait_for(g1, lambda s: "Bye-bye," in ((s.get("pc_storage") or {}).get("message") or ""), "Bye-bye msg")
        g1.tap("a", gap=2)
        idle_storage(g1)
        require(g1.st()["boxed"][0] == 1, f"releasing RATTATA must leave 1 mon (Egg) in BOX 1: {g1.st()['boxed']}")
        close_storage_all(g1)
    finally:
        g1.close()
        _cleanup_game_dirs(g1)
        shutil.rmtree(work1, ignore_errors=True)

    # 2. Party mon holding ORANGE_MAIL refuses Store ("Please remove the MAIL.")
    sb2 = SaveBuilder()
    sb2.position("ViridianCity_PokemonCenter_1F", 11, 2)
    sb2.flag("FLAG_SYS_NOT_SOMEONES_PC", True)
    sb2.party_add("PIKACHU", 25, moves=["THUNDER_SHOCK"])
    sb2.party_add("CHARMANDER", 20, held_item="ORANGE_MAIL", moves=["EMBER"])
    g2, work2 = _boot_builder(sb2)
    try:
        enter_storage_option(g2, 1)
        select_party_slot(g2, 1)
        storage_popup_action(g2, 1, "CHARMANDER")
        ack_storage_error(g2, "Please remove the MAIL.")
        require(len(g2.st()["party"]) == 2 and g2.st()["boxed"][0] == 0, "Mail-holding mon must not be deposited")
        close_storage_all(g2)
    finally:
        _close(g2, work2, "ps05")


@case("ps06-box-30-slot-capacity-and-party-6-slot-withdraw-guard", "Full 30-slot `BOX 1` deposit guard (fallback to `BOX 2`) & full 6-mon party `Withdraw` guard")
def ps06_box_30_slot_capacity_and_party_6_slot_withdraw_guard():
    sb = SaveBuilder()
    sb.position("ViridianCity_PokemonCenter_1F", 11, 2)
    sb.flag("FLAG_SYS_NOT_SOMEONES_PC", True)
    for sp in ("PIKACHU", "CHARMANDER", "SQUIRTLE", "BULBASAUR", "EEVEE", "SNORLAX"):
        sb.party_add(sp, 25, moves=["TACKLE"])
    for i in range(30):
        sb.pc_box_add(0, "PIDGEY", 5 + (i % 15), moves=["TACKLE"])
    sb.pc_box_add(1, "VULPIX", 20, moves=["EMBER"])

    g, work = _boot_builder(sb)
    try:
        require(len(g.st()["party"]) == 6 and g.st()["boxed"][0] == 30 and g.st()["boxed"][1] == 1,
                "initial 6-party + 30-box setup mismatch")

        # 1. With a full 6-mon party, attempting Withdraw refuses with "Your party's full!"
        enter_storage_option(g, 0)  # WITHDRAW POKéMON
        select_box_slot(g, 0, 0)
        storage_popup_action(g, 2, "PIDGEY")
        ack_storage_error(g, "Your party's full!")
        require(len(g.st()["party"]) == 6 and g.st()["boxed"][0] == 30, "full-party Withdraw must not mutate")

        # 2. In DEPOSIT POKéMON, choosing full BOX 1 refuses ("The BOX is full."), then choosing BOX 2 succeeds!
        exit_storage_to_root(g)
        enter_storage_option(g, 1)  # DEPOSIT POKéMON
        select_party_slot(g, 5)
        storage_popup_action(g, 1, "SNORLAX")
        _wait_for(g, lambda s: (s.get("pc_storage") or {}).get("chooser") is not None, "deposit chooser")
        require(g.st()["pc_storage"]["chooser"]["selected_box"] == 0, "chooser should start at BOX 1 (0)")
        g.tap("a", gap=2)
        ps_full = _wait_for(
            g,
            lambda s: (s.get("pc_storage") or {}).get("task") == "Deposit(4)",
            "full box refusal Deposit(4)",
        )["pc_storage"]
        require("BOX is full" in ps_full["message"], f"unexpected full-box message: {ps_full['message']!r}")
        g.tap("a", gap=2)  # Dismiss full-box message -> back to Deposit(1) chooser
        _wait_for(g, lambda s: (s.get("pc_storage") or {}).get("task") == "Deposit(1)", "chooser after full box")
        g.tap("right", gap=2)  # Move chooser to BOX 2 (selected_box == 1)
        require(g.st()["pc_storage"]["chooser"]["selected_box"] == 1, "chooser must move to BOX 2")
        g.tap("a", gap=2)
        idle_storage(g)
        require(
            len(g.st()["party"]) == 5 and g.st()["boxed"][0] == 30 and g.st()["boxed"][1] == 2,
            f"fallback deposit to BOX 2 failed: party={len(g.st()['party'])} boxed={g.st()['boxed'][:3]}",
        )
        close_storage_all(g)
    finally:
        _close(g, work, "ps06")


@case("ps07-sevii-disabled-pc-storage-gate", "`OneIsland_PokemonCenter_1F` `FLAG_SYS_PC_STORAGE_DISABLED` lockout vs post-recovery access")
def ps07_sevii_disabled_pc_storage_gate():
    # Note: In OneIsland_PokemonCenter_1F, Celio's Network Machine occupies x=12..17,
    # so the PC metatile (`0x83` MB_PC) is at `(9, 1)`, approached from `(9, 2)` facing `"up"`.
    # 1. With FLAG_SYS_PC_STORAGE_DISABLED set, EventScript_PC jumps to EventScript_PCDisabled,
    #    prints OneIsland_PokemonCenter_1F_Text_UsualPCServicesUnavailable, and returns to overworld
    #    without ever opening CreatePCMenu (mchoice) or StorageRuntime!
    sb1 = SaveBuilder()
    sb1.position("OneIsland_PokemonCenter_1F", 9, 3)
    sb1.var("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F", 2)
    sb1.flag("FLAG_SYS_NOT_SOMEONES_PC", True)
    sb1.flag("FLAG_SYS_PC_STORAGE_DISABLED", True)
    sb1.party_add("CHARIZARD", 60, moves=["FLAMETHROWER"])
    g1, work1 = _boot_builder(sb1)
    try:
        g1.nav_to(9, 2)
        g1.face("up")
        seen: list[str] = []
        g1.tap("a", gap=2)
        saw_dialog = False
        for _ in range(400):
            st = g1.st()
            _record_field_text(st, seen)
            require(st.get("mchoice") is None and st.get("pc_storage") is None and st["mode"] != "pc",
                    f"disabled PC must never open mchoice or pc mode: {st}")
            if st["mode"] == "dialog" or st.get("script"):
                saw_dialog = True
                if _field_ack_ready(st):
                    g1.tap("a", gap=2)
                else:
                    g1.step(2)
            elif saw_dialog and st["mode"] == "overworld" and not st.get("locked"):
                break
            else:
                g1.step(2)
        else:
            raise AssertionError(f"disabled PC script never returned to overworld: {g1.st()}")
        joined = " ".join(seen)
        require("usual PC services" in joined or "aren't" in joined,
                f"expected One Island unavailable PC dialogue, got {joined!r}")
    finally:
        g1.close()
        _cleanup_game_dirs(g1)
        shutil.rmtree(work1, ignore_errors=True)

    # 2. Control check on the exact same OneIsland_PokemonCenter_1F `(9, 1)` terminal once
    #    FLAG_SYS_PC_STORAGE_DISABLED is cleared: mchoice & Player's PC open normally!
    sb2 = SaveBuilder()
    sb2.position("OneIsland_PokemonCenter_1F", 9, 3)
    sb2.var("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F", 6)
    sb2.flag("FLAG_SYS_NOT_SOMEONES_PC", True)
    sb2.flag("FLAG_SYS_PC_STORAGE_DISABLED", False)
    sb2.party_add("CHARIZARD", 60, moves=["FLAMETHROWER"])
    g2, work2 = _boot_builder(sb2)
    try:
        mc, _ = open_center_pc(g2, terminal=(9, 1))
        require(mc["items"][0] == "BILL'S PC", f"expected BILL'S PC once Network Machine restored: {mc}")
        open_center_players_pc(g2, terminal=(9, 1))
        close_player_pc_to_overworld(g2, is_bedroom=False)
    finally:
        _close(g2, work2, "ps07")


@case("ps08-players-pc-and-bedroom-pc-item-storage-matrix", "Bedroom PC & `{PLAYER}'s PC` Item Storage: empty msg, single/stack deposit, 30-stack cap, withdraw, `GIVE`, `SELECT` reorder, & full-Bag guard")
def ps08_players_pc_and_bedroom_pc_item_storage_matrix():
    # 1. Bedroom PC (`PalletTown_PlayersHouse_2F` at `(1, 2)`):
    #    empty WITHDRAW check, single & partial-stack DEPOSIT, SELECT reorder, WITHDRAW stack, & GIVE to party
    sb1 = SaveBuilder()
    sb1.position("PalletTown_PlayersHouse_2F", 1, 2)
    sb1.party_add("PIKACHU", 25, moves=["THUNDER_SHOCK"])
    sb1.party_add("EEVEE", 20, moves=["TACKLE"])
    sb1.data["bag"]["slots"] = [["ANTIDOTE", 1], ["POTION", 15], ["SUPER_POTION", 5], ["REPEL", 3]]
    g1, work1 = _boot_builder(sb1)
    try:
        open_bedroom_pc(g1)
        open_pc_item_submenu(g1)

        # Empty pc_items -> WITHDRAW ITEM stays on pc_page == 2 with "There are no items."
        pc_item_move_cursor(g1, 2, 0)
        g1.tap("a", gap=2)
        st = g1.st()
        require(
            st.get("pc_page") == 2 and st.get("pc_item_msg") == "There are no items.",
            f"expected stay on pc_page==2 with 'There are no items.', got page={st.get('pc_page')} msg={st.get('pc_item_msg')!r}",
        )

        # DEPOSIT ITEM (row 1 on pc_page == 2 -> pc_page == 4)
        pc_item_move_cursor(g1, 2, 1)
        g1.tap("a", gap=2)
        _wait_for(g1, lambda s: s.get("pc_page") == 4, "Deposit Item page 4")

        # Deposit single ANTIDOTE (no quantity prompt)
        pc_item_move_cursor(g1, 4, 0)
        g1.tap("a", gap=2)
        st = g1.st()
        require(
            "Stored" in (st.get("pc_item_msg") or "") and st["pc_items"] == ["ANTIDOTEx1"] and g1.bag_count("ANTIDOTE") == 0,
            f"single-item PC deposit failed: pc_items={st.get('pc_items')} bag={st.get('bag')} msg={st.get('pc_item_msg')!r}",
        )

        # Deposit partial stack of POTION (12 out of 15 using RIGHT +10 and UP +1)
        pc_item_move_cursor(g1, 4, 0)  # POTION is now row 0 in Bag
        g1.tap("a", gap=2)
        pc_item_choose_qty(g1, 12)
        require(
            _pc_item_count(g1, "POTION") == 12 and g1.bag_count("POTION") == 3,
            f"partial stack deposit failed: pc_items={g1.st()['pc_items']} bag={g1.st()['bag']}",
        )

        # Deposit 3 SUPER_POTION so pc_items has 3 distinct stacks for SELECT reordering
        pc_item_move_cursor(g1, 4, 1)  # SUPER_POTION
        g1.tap("a", gap=2)
        pc_item_choose_qty(g1, 3)
        require(g1.st()["pc_items"] == ["ANTIDOTEx1", "POTIONx12", "SUPER_POTIONx3"],
                f"unexpected pc_items before reorder: {g1.st()['pc_items']}")

        # Back to pc_page == 2 -> open WITHDRAW ITEM (pc_page == 3)
        g1.tap("b", gap=2)
        _wait_for(g1, lambda s: s.get("pc_page") == 2, "back to pc_page 2")
        pc_item_move_cursor(g1, 2, 0)
        g1.tap("a", gap=2)
        _wait_for(g1, lambda s: s.get("pc_page") == 3, "Withdraw Item page 3")

        # SELECT reorder: move row 2 (SUPER_POTION) to row 0
        pc_item_move_cursor(g1, 3, 2)
        g1.tap("select", gap=2)
        pc_item_move_cursor(g1, 3, 0)
        g1.tap("a", gap=2)
        require(
            g1.st()["pc_items"] == ["SUPER_POTIONx3", "ANTIDOTEx1", "POTIONx12"],
            f"SELECT slot reorder failed: {g1.st()['pc_items']}",
        )

        # Withdraw 4 POTION back to Bag (row 2 -> submenu 0 WITHDRAW -> qty 4)
        pc_item_move_cursor(g1, 3, 2)
        g1.tap("a", gap=2)
        _wait_for(g1, lambda s: s.get("pc_submenu") == 0, "Item PC submenu")
        g1.tap("a", gap=2)  # WITHDRAW
        pc_item_choose_qty(g1, 4)
        require(
            "Withdrawn" in (g1.st().get("pc_item_msg") or "")
            and _pc_item_count(g1, "POTION") == 8
            and g1.bag_count("POTION") == 7,
            f"PC item withdraw failed: pc_items={g1.st()['pc_items']} bag={g1.st()['bag']}",
        )

        # GIVE ANTIDOTE (row 1) directly from PC to PIKACHU (party[0])
        pc_item_move_cursor(g1, 3, 1)
        g1.tap("a", gap=2)
        _wait_for(g1, lambda s: s.get("pc_submenu") == 0, "Item PC submenu for GIVE")
        g1.tap("down", gap=2)  # submenu 1 = GIVE
        require(g1.st().get("pc_submenu") == 1, f"expected submenu==1 (GIVE), got {g1.st().get('pc_submenu')}")
        g1.tap("a", gap=2)
        _wait_for(g1, lambda s: s.get("pc_page") == 5, "Item PC GIVE party page 5")
        pc_item_move_cursor(g1, 5, 0)
        g1.tap("a", gap=2)
        _wait_for(g1, lambda s: s.get("pc_page") == 3, "return to page 3 after GIVE")
        require(
            g1.st()["party"][0]["item"] == "ANTIDOTE" and _pc_item_count(g1, "ANTIDOTE") == 0,
            f"PC GIVE to party mon failed: party0={g1.st()['party'][0]} pc_items={g1.st()['pc_items']}",
        )

        close_player_pc_to_overworld(g1, is_bedroom=True)
    finally:
        g1.close()
        _cleanup_game_dirs(g1)
        shutil.rmtree(work1, ignore_errors=True)

    # 2. Pokémon Center `{PLAYER}'s PC`: 30-stack PC full deposit refusal & 42-slot full-Bag withdraw refusal
    distinct_items = _items_in_pocket("ITEMS", 43)
    sb2 = SaveBuilder()
    sb2.position("ViridianCity_PokemonCenter_1F", 11, 2)
    sb2.flag("FLAG_SYS_NOT_SOMEONES_PC", True)
    sb2.party_add("PIKACHU", 25, moves=["THUNDER_SHOCK"])
    # Put 30 distinct stacks in PC (items[0..30]), and 42 distinct ITEMS-pocket stacks in Bag (items[1..43]):
    # - items[0] is ONLY in PC -> withdrawing it into a 42-item full ITEMS pocket must fail!
    # - items[30] is ONLY in Bag -> depositing it into a 30-stack full PC must fail!
    sb2.data["bag"]["slots"] = [[name, 1] for name in distinct_items[1:43]]
    for name in distinct_items[:30]:
        sb2.pc_item_add(name, 1)

    g2, work2 = _boot_builder(sb2)
    try:
        open_center_players_pc(g2)
        open_pc_item_submenu(g2)

        # 2a. Full Bag refusal when withdrawing items[0] (row 0 in PC)
        pc_item_move_cursor(g2, 2, 0)  # WITHDRAW ITEM
        g2.tap("a", gap=2)
        _wait_for(g2, lambda s: s.get("pc_page") == 3, "Withdraw page 3")
        pc_item_move_cursor(g2, 3, 0)
        g2.tap("a", gap=2)
        _wait_for(g2, lambda s: s.get("pc_submenu") == 0, "Withdraw submenu")
        g2.tap("a", gap=2)
        require(
            g2.st().get("pc_item_msg") == "There is no more\nroom in the BAG."
            and len(g2.st()["pc_items"]) == 30,
            f"expected full-Bag withdraw refusal, got msg={g2.st().get('pc_item_msg')!r}",
        )

        # 2b. Full 30-stack PC refusal when depositing distinct_items[30] (row 29 in Bag)
        for _ in range(6):
            if g2.st().get("pc_page") == 2:
                break
            g2.tap("b", gap=2)
        _wait_for(g2, lambda s: s.get("pc_page") == 2, "back to page 2")
        pc_item_move_cursor(g2, 2, 1)  # DEPOSIT ITEM
        g2.tap("a", gap=2)
        _wait_for(g2, lambda s: s.get("pc_page") == 4, "Deposit page 4")
        pc_item_move_cursor(g2, 4, 29)  # distinct_items[30], not present in PC's 0..30
        g2.tap("a", gap=2)
        require(
            g2.st().get("pc_item_msg") == "There's no room to\nstore items."
            and len(g2.st()["pc_items"]) == 30
            and g2.bag_count(distinct_items[30]) == 1,
            f"expected 30-stack PC full refusal, got msg={g2.st().get('pc_item_msg')!r}",
        )

        close_player_pc_to_overworld(g2, is_bedroom=False)
    finally:
        _close(g2, work2, "ps08")


@case("ps09-mailbox-empty-store-read-give-and-move-to-bag", "PC `MAILBOX`: empty check, Easy Chat write + Party `TAKE` to PC, `READ`, `GIVE` to mon, & `MOVE TO BAG`")
def ps09_mailbox_empty_store_read_give_and_move_to_bag():
    sb = SaveBuilder()
    sb.position("ViridianCity_PokemonCenter_1F", 11, 2)
    sb.flag("FLAG_SYS_NOT_SOMEONES_PC", True)
    sb.party_add("PIKACHU", 25, moves=["THUNDER_SHOCK"])
    sb.party_add("EEVEE", 20, moves=["TACKLE"])
    sb.give_item("ORANGE_MAIL", 2)
    g, work = _boot_builder(sb)
    try:
        # 1. Empty MAILBOX prints "There's no MAIL here." (`gText_TheresNoMailHere`) and returns to TopInput
        open_center_players_pc(g)
        player_pc_select_top_row(g, 1)  # MAILBOX
        mb_empty = _wait_for(
            g,
            lambda s: ((s.get("mailbox_native") or {}).get("controller") or {}).get("message") == "gText_TheresNoMailHere",
            "empty mailbox message",
        )["mailbox_native"]
        raw_bytes = (mb_empty.get("message") or {}).get("raw") or []
        if raw_bytes:
            decoded = decode_field_text(raw_bytes)
            require("no MAIL here" in decoded, f"unexpected decoded empty mail text: {decoded!r}")
        wait_player_pc_top(g)
        close_player_pc_to_overworld(g, is_bedroom=False)

        # 2. Attach & write 2 ORANGE_MAILs via FieldBag -> Easy Chat, and send both to PC Mailbox via Party -> MAIL -> TAKE!
        attach_and_write_mail_from_bag(g, "ORANGE_MAIL", party_slot=0)
        send_party_mail_to_pc(g, party_slot=0)
        attach_and_write_mail_from_bag(g, "ORANGE_MAIL", party_slot=1)
        send_party_mail_to_pc(g, party_slot=1)
        require(g.bag_count("ORANGE_MAIL") == 0, f"both ORANGE_MAILs should now reside in PC Mailbox: {g.st()['bag']}")

        # 3. Open {PLAYER}'s PC -> MAILBOX (count == 2)
        open_center_players_pc(g)
        player_pc_select_top_row(g, 1)

        def _wait_mailbox_list() -> dict:
            for _ in range(600):
                st = g.st()
                mb = st.get("mailbox_native") or {}
                ctrl = mb.get("controller") or {}
                msg = mb.get("message") or {}
                if mb.get("phase") == "Field" and ctrl.get("task") == "Task_MailboxPcHandleInput" and not (mb.get("fade") or {}).get("active"):
                    return ctrl
                if msg.get("waiting_new_ab"):
                    g.tap("a", gap=2)
                else:
                    g.step(2)
            raise AssertionError(f"Mailbox list never became ready: {g.st().get('mailbox_native')}")

        def _open_mail_submenu_and_pick(sub_row: int):
            _wait_mailbox_list()
            g.tap("a", gap=2)  # Select first mail in list
            for _ in range(300):
                mb = g.st().get("mailbox_native") or {}
                ctrl = mb.get("controller") or {}
                msg = mb.get("message") or {}
                if ctrl.get("task") == "Task_MailSubmenuHandleInput":
                    cur = int(ctrl.get("menu_cursor", 0))
                    if cur == sub_row:
                        g.tap("a", gap=2)
                        return
                    g.tap("down" if cur < sub_row else "up", gap=2)
                elif msg.get("waiting_new_ab"):
                    g.tap("a", gap=2)
                else:
                    g.step(2)
            raise AssertionError(f"Mail submenu never reached row {sub_row}: {g.st().get('mailbox_native')}")

        ctrl = _wait_mailbox_list()
        require(ctrl["count"] == 2, f"expected 2 stored mails in PC Mailbox, got {ctrl}")

        # 3a. READ (submenu row 0) -> opens native mail reader -> B returns to Mailbox list with count == 2
        _open_mail_submenu_and_pick(0)
        mr = _wait_for(
            g,
            lambda s: (s.get("mail_native") or {}).get("show_callback") == "ShowMailCB_WaitButton",
            "native MailRead WaitButton",
        )["mail_native"]
        require(mr.get("message_exists") is True, f"expected written mail message on MailRead screen: {mr}")
        g.tap("b", gap=4)
        _wait_for(g, lambda s: s.get("mail_native") is None, "native MailRead closed")
        ctrl_after_read = _wait_mailbox_list()
        require(ctrl_after_read["count"] == 2, f"READ must preserve both mails in PC: {ctrl_after_read}")

        # 3b. GIVE (submenu row 2) -> transfers mail from PC Mailbox to itemless EEVEE (party[1])
        _open_mail_submenu_and_pick(2)
        _wait_for(
            g,
            lambda s: (s.get("mailbox_native") or {}).get("phase") == "Party"
            and (s.get("menu") or {}).get("state") == "party"
            and not (s.get("menu") or {}).get("entry"),
            "Mailbox GIVE party picker",
        )
        for _ in range(20):
            cur = int((g.st().get("menu") or {}).get("party_cursor") or 0)
            if cur == 1:
                g.tap("a", gap=3)
                break
            g.tap("right" if cur == 0 else "down", gap=2)
        # Acknowledge "MAIL was transferred from the MAILBOX." and wait for list reload
        for _ in range(400):
            mb = g.st().get("mailbox_native") or {}
            if mb.get("phase") == "Field" and (mb.get("controller") or {}).get("task") == "Task_MailboxPcHandleInput":
                break
            msg = mb.get("message") or {}
            if msg.get("waiting_new_ab") or mb.get("phase") == "PartyMessage":
                g.tap("a", gap=2)
            else:
                g.step(3)
        ctrl_after_give = _wait_mailbox_list()
        require(
            ctrl_after_give["count"] == 1 and g.st()["party"][1]["item"] == "ORANGE_MAIL",
            f"Mailbox GIVE failed: count={ctrl_after_give['count']} party1={g.st()['party'][1]}",
        )

        # 3c. MOVE TO BAG (submenu row 1) -> confirm YES -> erases message & returns ORANGE_MAIL to Bag!
        _open_mail_submenu_and_pick(1)
        for _ in range(300):
            mb = g.st().get("mailbox_native") or {}
            ctrl = mb.get("controller") or {}
            msg = mb.get("message") or {}
            if ctrl.get("task") == "Task_MoveToBagYesNoMenuHandleInput":
                require(ctrl.get("menu_cursor") == 0, f"expected YES default on MoveToBag Yes/No: {ctrl}")
                g.tap("a", gap=3)
                break
            if msg.get("waiting_new_ab"):
                g.tap("a", gap=2)
            else:
                g.step(2)
        else:
            raise AssertionError(f"MoveToBag Yes/No never appeared: {g.st().get('mailbox_native')}")

        saw_erased = False
        for _ in range(300):
            mb = g.st().get("mailbox_native") or {}
            ctrl = mb.get("controller") or {}
            msg = mb.get("message") or {}
            if ctrl.get("message") == "gText_MailReturnedToBagMessageErased":
                saw_erased = True
            if ctrl.get("task") == "Task_MailboxPcHandleInput" and not msg.get("active"):
                break
            if msg.get("waiting_new_ab"):
                g.tap("a", gap=2)
            else:
                g.step(2)
        ctrl_empty = _wait_mailbox_list()
        require(
            saw_erased and ctrl_empty["count"] == 0 and g.bag_count("ORANGE_MAIL") == 1,
            f"MOVE TO BAG failed: saw_erased={saw_erased} count={ctrl_empty['count']} bag={g.st()['bag']}",
        )

        # Cancel empty list -> TopInput -> logoff to overworld
        g.tap("b", gap=3)
        wait_player_pc_top(g)
        close_player_pc_to_overworld(g, is_bedroom=False)
    finally:
        _close(g, work, "ps09")


@case("ps10-prof-oaks-pc-pokedex-rating-and-hall-of-fame-pc", "`PROF. OAK's PC` Pokédex rating (`YES`) & `HALL OF FAME` PC (`HandleInput`, team/mon inspection, & logoff)")
def ps10_prof_oaks_pc_pokedex_rating_and_hall_of_fame_pc():
    ckpt = ROOT / "scripts" / "playthrough-checkpoints" / "m51_league_rematch.json"
    require(ckpt.is_file(), f"missing checkpoint {ckpt}")
    work = new_run_dir("frlg-ps-")
    sav = work / "save.json"
    shutil.copyfile(ckpt, sav)
    data = json.loads(sav.read_text())
    require("hall_of_fame_records" in data and len(data["hall_of_fame_records"]) >= 1,
            "m51_league_rematch.json must carry hall_of_fame_records")

    g = Game(save_path=sav, cwd=work)
    try:
        g.wait("control_ready", 400)
        # Setup warp to ViridianCity_PokemonCenter_1F and persist `work/save.json` so HallOfFamePc reads hall_of_fame_records
        g.cmd(cmd="warp", map="ViridianCity_PokemonCenter_1F", x=11, y=3)
        g.step(20)
        g.wait("control_ready", 300)
        g.save()
        mc, _ = open_center_pc(g)
        player_pc_label = f"{data['player_name']}'s PC"
        require(
            mc["items"] == ["BILL'S PC", player_pc_label, "PROF. OAK's PC", "HALL OF FAME", "LOG OFF"],
            f"unexpected Champion PC selector rows: {mc}",
        )

        # 1. PROF. OAK's PC (row 2): answer YES to "Would you like to get your POKéDEX rated?"
        choose_pc_selector_row(g, "PROF. OAK's PC")
        oak_lines: list[str] = []
        answered_yes = False
        for _ in range(2000):
            st = g.st()
            _record_field_text(st, oak_lines)
            if answered_yes and st.get("mchoice") is not None and st["mchoice"].get("items") != ["YES", "NO"]:
                break
            if answered_yes and st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
                open_center_pc(g)
                break
            inter = st.get("field_interaction") or {}
            dlg = inter.get("dialogue") or {}
            yn = inter.get("yes_no") or dlg.get("yes_no")
            if (yn and yn.get("input_ready")) or (st.get("mchoice") and st["mchoice"].get("items") == ["YES", "NO"]) or dlg.get("awaiting_choice"):
                g.tap("a", gap=2)  # YES
                answered_yes = True
            elif _field_ack_ready(st):
                g.tap("a", gap=2)
            else:
                g.step(4)
        else:
            raise AssertionError(f"PROF. OAK's PC never returned to PC selector: lines={oak_lines}")
        oak_text = " ".join(oak_lines)
        require(
            answered_yes and ("OAK" in oak_text and ("seen" in oak_text.lower() or "caught" in oak_text.lower() or "owned" in oak_text.lower())),
            f"expected Prof. Oak rating lines, got answered_yes={answered_yes} text={oak_text!r}",
        )

        # 2. HALL OF FAME (row 3): enter hof_pc -> HandleInput -> inspect mon/older team -> exit -> logoff!
        choose_pc_selector_row(g, "HALL OF FAME")
        st_hof = _wait_for(
            g,
            lambda s: s.get("mode") == "hof_pc" and (s.get("hof_pc") or {}).get("task") == "HandleInput",
            "Hall of Fame PC HandleInput",
        )
        hof0 = st_hof["hof_pc"]
        require(hof0["mon_count"] >= 1 and hof0["mon_info"] is not None and not hof0["corrupt_dialog"],
                f"invalid Hall of Fame PC initial state: {hof0}")

        # Cycle mon_index via DOWN (triggers PrintMonInfo -> HandleInput) if team has >1 mon
        if hof0["mon_count"] > 1:
            g.tap("down", gap=2)
            hof_mon1 = _wait_for(
                g,
                lambda s: (s.get("hof_pc") or {}).get("task") == "HandleInput"
                and (s.get("hof_pc") or {}).get("mon_index") == 1,
                "HOF PC second mon info",
            )["hof_pc"]
            require(hof_mon1["mon_info"] is not None, f"expected mon_info for slot 1: {hof_mon1}")

        # Press A: on multi-entry HOF (`team_index > 0`), advances to previous HOF team (`Draw -> PrintMonInfo -> HandleInput`)
        if hof0["team_index"] > 0:
            prev_team_idx = hof0["team_index"] - 1
            g.tap("a", gap=2)
            hof_prev = _wait_for(
                g,
                lambda s: (s.get("hof_pc") or {}).get("task") == "HandleInput"
                and (s.get("hof_pc") or {}).get("team_index") == prev_team_idx,
                "HOF PC previous team",
            )["hof_pc"]
            require(hof_prev["mon_info"] is not None, f"expected mon_info on older HOF record: {hof_prev}")

        # Press B to exit Hall of Fame PC back to PC selector, then B to log off to overworld!
        g.tap("b", gap=4)
        _wait_for(
            g,
            lambda s: s.get("mode") != "hof_pc"
            and s.get("hof_pc") is None
            and not s.get("hof_pc_return")
            and (s.get("mchoice") is not None or s.get("pc_hof_return_wait") is True or s.get("pc_select") is True),
            "PC selector after HOF PC exit",
        )
        logoff_center_pc(g, use_menu_row=False)
        require(g.st()["mode"] == "overworld", f"expected overworld after HOF PC logoff, got {g.st()['mode']}")
    finally:
        _close(g, work, "ps10")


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
    print(f"\nPC_STORAGE {passed}/{total} PASS in {time.monotonic() - t0:.1f}s", flush=True)
    return passed, failed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", action="store_true", help="List all PC Storage regression cases")
    ap.add_argument("--only", help="Comma-separated case IDs or short prefixes (e.g. ps01,ps08)")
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
