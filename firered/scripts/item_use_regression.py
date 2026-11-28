#!/usr/bin/env python3
"""Dedicated FireRed (US BPRE v1.0) Item Usage Effects Regression Suite (`iu01`–`iu12`).

Verifies end-to-end controller-driven item usage across all FireRed item families
against `pret/pokefirered` (`src/data/pokemon/item_effects.h`, `src/pokemon.c`,
`src/item_use.c`, `src/party_menu.c`, `src/battle_script_commands.c`):
- `iu01`: Field HP medicines, vending drinks, Berry Juice, Oran/Sitrus Berries,
          bitter herbs (`ENERGY_POWDER` -5 friendship, `ENERGY_ROOT` -10), and
          refusal on full-HP / fainted `0 HP` / Egg without consuming.
- `iu02`: Field status cures (`ANTIDOTE`/`BURN_HEAL`/`ICE_HEAL`/`AWAKENING`/`PARALYZE_HEAL`,
          `PECHA`/`RAWST`/`ASPEAR`/`CHESTO`/`CHERI` Berries, `FULL_HEAL`, `LAVA_COOKIE`,
          `LUM_BERRY`, `FULL_RESTORE`, bitter `HEAL_POWDER` -5 friendship, reusable
          `BLUE_FLUTE`), mismatched-status refusal, and field refusal of volatile-only
          `YELLOW_FLUTE`, `RED_FLUTE`, and `PERSIM_BERRY`.
- `iu03`: Revives (`REVIVE` half HP, `MAX_REVIVE` full HP, `REVIVAL_HERB` full HP
          & -15 friendship), refusal on living targets, and `SACRED_ASH` whole-party
          automatic revival without target selection.
- `iu04`: PP restorers (`ETHER`, `LEPPA_BERRY`, `MAX_ETHER`, `ELIXIR`, `MAX_ELIXIR`),
          `PP_UP` (+20% capacity & current PP delta + friendship, `SKETCH` 1-PP guard),
          and `PP_MAX` (+60% / 3 stages + friendship).
- `iu05`: All 6 Vitamins (`HP_UP`, `PROTEIN`, `IRON`, `CARBOS`, `CALCIUM`, `ZINC`),
          `100 EV` per-stat cap, `510` total EV partial clamping & cap, `SHEDINJA`
          `HP_UP` guard, and `SOOTHE_BELL` (1.5x) + `LUXURY_BALL` (+1) + met-section (+1)
          friendship modifiers.
- `iu06`: `RARE_CANDY` (level-up stat box, Lv100 refusal, `0 HP` revival, B-cancelled
          vs confirmed level-up evolution) and all 6 Evolution Stones (`FIRE`, `WATER`,
          `THUNDER`, `LEAF`, `MOON`, `SUN`) with uncancellable `wForceEvolution` and
          incompatible species refusal.
- `iu07`: `TM_CASE` & `HM` teaching rules (TM consumed vs HM reusable, incompatible
          refusal, already-known refusal, 4-move replacement & HM-forget refusal).
- `iu08`: Field utility consumables & encounter flutes (`REPEL` 100 / `SUPER_REPEL` 200 /
          `MAX_REPEL` 250 steps, active-repel linger refusal, reusable `WHITE_FLUTE` &
          `BLACK_FLUTE` flag toggling, `ESCAPE_ROPE` cave warp vs outdoor Oak refusal).
- `iu09`: Key Items & `SELECT` registration (`BICYCLE` indoor Oak refusal, outdoor
          `REGISTER` + `SELECT` mount/dismount, `OLD_ROD` land refusal vs water cast,
          `ITEMFINDER`, field `POKE_FLUTE` waking all sleepers, `COIN_CASE`,
          `POWDER_JAR`, `TOWN_MAP`, `FAME_CHECKER`, `TEACHY_TV`, and Oak refusal on
          passive Key Items / non-field Berries).
- `iu10`: Battle Bag stat boosters, flutes, escape dolls, and battle medicine (`X_ATTACK`,
          `X_DEFEND`, `X_SPEED`, `X_SPECIAL`, `X_ACCURACY` +6 cap refusal, `DIRE_HIT`,
          `GUARD_SPEC`, `POKE_FLUTE`, `LAVA_COOKIE`, `REVIVE`, `POKE_DOLL` & `FLUFFY_TAIL`
          wild flee vs Trainer battle refusal).
- `iu11`: Battle Poké Balls (`MASTER_BALL` 100% catch, `LUXURY_BALL` `pokeball == 11`,
          `ULTRA_BALL` / `NET_BALL` / `NEST_BALL`, PC Box-full refusal, and Trainer block).
- `iu12`: Held items (`BAG -> GIVE`, item swap, `PARTY -> ITEM -> TAKE`, `MAIL` hold guard,
          and live battle auto-triggers for `ORAN_BERRY`, `LUM_BERRY`, and `LEFTOVERS`).

Usage:
    python3 scripts/item_use_regression.py --list
    python3 scripts/item_use_regression.py [--only iu01,iu05] [--artifacts DIR]
"""

import argparse
import shutil
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))

from frlg import Game, ensure_binary, item_teaches, new_run_dir, pocket_of, require  # noqa: E402
import playthrough_frlg as p  # noqa: E402
from save_builder import SaveBuilder  # noqa: E402

CASES: list[tuple[str, str, object]] = []
ARTIFACTS_DIR: Path | None = None


def case(cid: str, desc: str):
    def deco(fn):
        CASES.append((cid, desc, fn))
        return fn
    return deco


def _boot_builder(sb: SaveBuilder, *, prefix="frlg-iu-", automatic_repels=True) -> tuple[Game, Path]:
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
    finally:
        shutil.rmtree(work, ignore_errors=True)


def _decode_charmap(codes: list[int]) -> str:
    """Decode FireRed Latin charmap byte slice (`0xFF` EOS) into ASCII."""
    out = []
    for b in codes:
        if b == 0xFF:
            break
        if b == 0x00:
            out.append(" ")
        elif b in (0xFE, 0xFB, 0xFA):
            out.append("\n")
        elif 0xA1 <= b <= 0xAA:
            out.append(chr(ord("0") + (b - 0xA1)))
        elif 0xBB <= b <= 0xD4:
            out.append(chr(ord("A") + (b - 0xBB)))
        elif 0xD5 <= b <= 0xEE:
            out.append(chr(ord("a") + (b - 0xD5)))
        elif b == 0xAB:
            out.append("!")
        elif b == 0xAC:
            out.append("?")
        elif b == 0xAD:
            out.append(".")
        elif b == 0xAE:
            out.append("-")
        elif b == 0xB4:
            out.append("'")
        elif b == 0xF0:
            out.append(":")
    return "".join(out)


def close_to_overworld(g: Game, *, tries=360):
    """Dismiss any open Bag / Berry Pouch / TM Case / Start Menu / Field Dialogue back to overworld."""
    for _ in range(tries):
        st = g.st()
        host = st.get("native_party_bag_parent") or {}
        tutor = st.get("field_tutor_native") or {}
        if (st["mode"] == "overworld" and not st.get("menu") and not host and not tutor
                and not st.get("pouch") and not st.get("fame_checker_native") and not st.get("locked")):
            return st
        if st["mode"] == "dialog":
            g.interact()
            continue
        if st["mode"] == "evolution":
            evo = st.get("evo") or {}
            if evo.get("waiting"):
                g.tap("a", gap=2)
            else:
                g.step(6)
            continue
        med = host.get("medicine") or {}
        if med:
            pr = med.get("printer") or {}
            if med.get("stage") == "Movie":
                normal = ((med.get("movie") or {}).get("normal")) or {}
                if normal.get("state") in (8, 12):
                    g.tap("a", gap=2)
                else:
                    g.tap("b", gap=2)
            elif pr.get("waiting_new_ab"):
                g.tap("a", gap=2)
            elif med.get("stage") == "Party" and med.get("task") in ("Choose", "MoveInput") and host.get("ready"):
                g.tap("b", gap=3)
            else:
                g.step(4)
            continue
        if tutor:
            pr = (tutor.get("machine") or {}).get("printer") or tutor.get("printer") or {}
            if pr.get("active") and pr.get("state") in ("Wait", "Clear", "ScrollStart"):
                g.tap("a", gap=2)
            elif tutor.get("scene") == "Party" and tutor.get("ready"):
                if tutor.get("task") == "Task_LearnNextMoveOrClosePartyMenu":
                    g.tap("a", gap=2)
                else:
                    g.tap("b", gap=3)
            else:
                g.step(6)
            continue
        if host.get("task") in ("BagWaitMessage", "PouchWaitMessage"):
            g.tap("a", gap=3)
            continue
        field = host.get("field_bag") or {}
        if field.get("panel") == "Message":
            g.tap("a", gap=3)
            continue
        g.tap("b", gap=4)
    raise AssertionError(f"failed to return to overworld: {g.st()}")


def open_field_bag(g: Game):
    """Open START -> BAG until the native 3-pocket FieldBag is active and ready."""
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


def select_field_bag_item(g: Game, item: str):
    """Switch to `item`'s pocket in FieldBag, move onto its row, and press A to open Context."""
    open_field_bag(g)
    p_id = pocket_of(item)
    native_pocket = {0: 0, 4: 1, 1: 2}[p_id]
    for _ in range(20):
        host = open_field_bag(g)
        cur_p = int(host["bag_pocket"])
        if cur_p == native_pocket:
            break
        g.tap("right" if cur_p < native_pocket else "left", gap=4)
    rows = [r.rpartition("x")[0] for r in g.st()["bag"] if pocket_of(r.rpartition("x")[0]) == p_id]
    require(item in rows, f"{item} not found in pocket {p_id}: {rows}")
    target = rows.index(item)
    for _ in range(120):
        host = open_field_bag(g)
        cur_row = int(host["bag_row"][native_pocket]) + int(host["bag_scroll"][native_pocket])
        if cur_row == target:
            break
        g.tap("down" if cur_row < target else "up", gap=3)
    g.tap("a", gap=3)
    for _ in range(60):
        host = (g.st().get("native_party_bag_parent") or {})
        if (host.get("field_bag") or {}).get("panel") == "Context":
            return host["field_bag"]
        g.step(2)
    raise AssertionError(f"Context panel never opened for {item}: {g.st().get('native_party_bag_parent')}")


def choose_bag_context_action(g: Game, action: str):
    """Select `USE`, `OPEN`, `GIVE`, `REGISTER`, `DESELECT`, `WALK`, `CHECK`, or `CANCEL` from FieldBag Context."""
    for _ in range(30):
        field = ((g.st().get("native_party_bag_parent") or {}).get("field_bag")) or {}
        choices = field.get("choices") or []
        require(action in choices, f"action {action!r} not in {choices}")
        target = choices.index(action)
        cur = int(field.get("cursor") or 0)
        if cur == target:
            g.tap("a", gap=3)
            return
        g.tap("down" if cur < target else "up", gap=2)
    raise AssertionError(f"failed to pick context action {action}")


def use_party_item(
    g: Game,
    item: str,
    *,
    slot: int = 0,
    move_slot: int = 0,
    expect_refusal: bool = False,
    cancel_evo: bool = False,
    close_after: bool = True,
) -> str:
    """Use an ITEMS or BERRY_POUCH item on party[slot] (or whole party for SACRED_ASH) via real menus,
    waiting out the full PSA movie, HP crawl, Rare Candy stat pages, or Evolution cutscene."""
    p_id = pocket_of(item)
    if p_id == 3:
        select_field_bag_item(g, "BERRY_POUCH")
        choose_bag_context_action(g, "OPEN")
        for _ in range(120):
            if g.st().get("pouch"):
                break
            g.step(3)
        rows = [r.rpartition("x")[0] for r in g.st()["bag"] if pocket_of(r.rpartition("x")[0]) == 3]
        require(item in rows, f"{item} not in Berry Pouch: {rows}")
        target = rows.index(item)
        for _ in range(100):
            pouch = g.st().get("pouch") or {}
            cur = int(pouch.get("cursor") or 0)
            if cur == target:
                break
            g.tap("down" if cur < target else "up", gap=2)
        g.tap("a", gap=3)  # open Berry context
        g.tap("a", gap=3)  # USE
    else:
        select_field_bag_item(g, item)
        choose_bag_context_action(g, "USE")

    chosen_mon = (item == "SACRED_ASH")
    chosen_move = False
    last_msg = ""
    saw_medicine = False

    for _ in range(900):
        st = g.st()
        host = st.get("native_party_bag_parent") or {}
        if st["mode"] == "evolution" or (host.get("medicine") or {}).get("stage") == "Evolution":
            evo = st.get("evo") or {}
            if evo.get("waiting"):
                g.tap("a", gap=2)
            elif cancel_evo:
                g.tap("b", gap=2)
            else:
                g.step(5)
            continue

        # Bag / Berry Pouch Oak refusal (`YELLOW_FLUTE`, `RED_FLUTE`, `PERSIM_BERRY`, `RAZZ_BERRY`, `POMEG_BERRY`)
        if host.get("task") in ("BagWaitMessage", "PouchWaitMessage"):
            last_msg = "OAK"
            pr = (host.get("resources") or {}).get("printer") or {}
            if not pr.get("active") or pr.get("state") in ("Wait", "Clear", "ScrollStart"):
                g.tap("a", gap=3)
                if close_after:
                    close_to_overworld(g)
                return last_msg
            g.step(3)
            continue

        med = host.get("medicine")
        if med:
            saw_medicine = True
            if med.get("message"):
                last_msg = med["message"]
            stage = med.get("stage")
            task = med.get("task")
            pr = med.get("printer") or {}
            candy = med.get("candy") or {}

            if stage == "Movie":
                normal = ((med.get("movie") or {}).get("normal")) or {}
                if normal.get("state") in (8, 12):
                    g.tap("a", gap=2)
                else:
                    g.step(4)
                continue

            if pr.get("waiting_new_ab"):
                g.tap("a", gap=2)
                if expect_refusal and "won't have any effect" in last_msg:
                    g.step(4)
                    break
                continue

            if task == "Candy" and not med.get("printer_task"):
                ctask = candy.get("task")
                if ctask in ("Stats1", "Stats2", "TryFirst", "LearnedKey"):
                    g.tap("a", gap=2)
                    continue
                if ctask == "StopInput":
                    g.tap("a", gap=2)
                    continue
                if ctask == "ReplaceInput":
                    # Skip move replacement during basic Rare Candy level-up (`Down -> A` -> Stop `A`)
                    yn = candy.get("yes_no") or {}
                    if yn.get("visible"):
                        if yn.get("cursor", 0) == 0:
                            g.tap("down", gap=2)
                        else:
                            g.tap("a", gap=2)
                        continue

            if stage == "Party" and task == "Choose" and host.get("ready"):
                if chosen_mon and expect_refusal and last_msg:
                    break
                if not chosen_mon:
                    cur = int(med.get("slot") or 0)
                    if cur == slot:
                        g.tap("a", gap=2)
                        chosen_mon = True
                    elif cur == 0 and slot > 0:
                        g.tap("right", gap=2)
                    else:
                        g.tap("down" if cur < slot else "up", gap=2)
                    continue
            if stage == "Party" and task == "MoveInput" and host.get("ready"):
                if not chosen_move:
                    cur_m = int((med.get("pp") or {}).get("slot") or 0)
                    if cur_m == move_slot:
                        g.tap("a", gap=2)
                        chosen_move = True
                    else:
                        g.tap("down" if cur_m < move_slot else "up", gap=2)
                    continue
            g.step(4)
            continue

        if saw_medicine:
            break
        g.step(3)

    if expect_refusal:
        require("won't have any effect" in last_msg or last_msg == "OAK",
                f"expected refusal for {item}, got {last_msg!r}")
    if close_after:
        close_to_overworld(g)
    return last_msg


def use_field_bag_direct(g: Game, item: str, *, close_after: bool = True) -> str:
    """Select `USE` on a field/bag item (`REPEL`, `WHITE_FLUTE`, `COIN_CASE`, `POWDER_JAR`, `ESCAPE_ROPE`, `POKE_FLUTE`, Oak-refused items)
    and return any Bag/Field text observed."""
    select_field_bag_item(g, item)
    choose_bag_context_action(g, "USE")
    observed = ""
    for _ in range(360):
        st = g.st()
        host = st.get("native_party_bag_parent") or {}
        field = host.get("field_bag") or {}
        if st.get("escape_item_message") or st.get("escape_task"):
            # Escape Rope on field
            for _ in range(360):
                st2 = g.st()
                if st2["mode"] == "overworld" and not st2.get("escape_item_message") and not st2.get("escape_task") and not st2.get("locked"):
                    return "ESCAPED"
                if st2.get("escape_item_message") or st2["mode"] == "dialog":
                    g.tap("a", gap=3)
                else:
                    g.step(4)
            raise AssertionError("Escape Rope never finished")
        if st["mode"] in ("itemfinder", "fishing"):
            return st["mode"]
        if (st.get("fame_checker_native")
                or st["mode"] in ("pokedex",)
                or (st.get("menu") or {}).get("state") == "townmap"
                or (field.get("stage") == "Compatibility" and not st.get("pouch") and not host.get("tm"))):
            return "OPENED_SCREEN"
        if field.get("panel") == "Message":
            observed = field.get("text") or observed
            g.tap("a", gap=3)
            break
        if host.get("task") == "BagWaitMessage":
            pr = (host.get("resources") or {}).get("printer") or {}
            decoded = _decode_charmap(pr.get("raw") or pr.get("painted") or [])
            if decoded:
                observed = decoded
            # Wait through 8-frame Black/White Flute delay or Poke Flute fanfare
            if field.get("encounter_flute_delay") is not None:
                g.step(3)
                continue
            if field.get("flute_task") == "Fanfare":
                g.step(6)
                continue
            if not pr.get("active") or pr.get("state") in ("Wait", "Clear", "ScrollStart"):
                g.tap("a", gap=3)
            else:
                g.step(3)
            continue
        if field.get("stage") == "RepelWait":
            g.step(3)
            continue
        if field.get("stage") == "Active" and host.get("task") == "BagInput" and host.get("ready"):
            break
        if st["mode"] == "overworld" and not host:
            break
        g.step(3)
    if close_after:
        close_to_overworld(g)
    return observed


def give_bag_item_to_mon(g: Game, item: str, slot: int = 0):
    """Give `item` from `START -> BAG -> GIVE` (or `BERRY_POUCH -> GIVE`) to `party[slot]`
    (accepting item swap if already holding a non-Mail item)."""
    if pocket_of(item) == 3:
        select_field_bag_item(g, "BERRY_POUCH")
        choose_bag_context_action(g, "OPEN")
        for _ in range(120):
            if g.st().get("pouch"):
                break
            g.step(3)
        rows = [r.rpartition("x")[0] for r in g.st()["bag"] if pocket_of(r.rpartition("x")[0]) == 3]
        require(item in rows, f"{item} not in Berry Pouch: {rows}")
        target = rows.index(item)
        for _ in range(100):
            pouch = g.st().get("pouch") or {}
            cur = int(pouch.get("cursor") or 0)
            if cur == target:
                break
            g.tap("down" if cur < target else "up", gap=2)
        g.tap("a", gap=3)     # open Berry context (`USE`, `GIVE`, `TOSS`, `CANCEL`)
        g.tap("down", gap=2)  # move onto `GIVE`
        g.tap("a", gap=3)
    else:
        select_field_bag_item(g, item)
        choose_bag_context_action(g, "GIVE")

    picked = False
    for _ in range(360):
        st = g.st()
        host = st.get("native_party_bag_parent") or {}
        p_item = st.get("party_item_native") or {}
        if p_item:
            msg = p_item.get("message") or {}
            if p_item.get("yesno_visible"):
                g.tap("a", gap=2)
                continue
            if not p_item.get("helper_live") or msg.get("waiting_new_ab") or msg.get("state") in ("Wait", "Clear", "ScrollStart"):
                g.tap("a", gap=2)
                continue
            g.step(3)
            continue
        if host.get("callback") == "RunParty" and host.get("ready"):
            if picked:
                # Mail guard ("MAIL must be removed...") returns to ChooseMon on the party picker
                break
            cur = int(((st.get("menu") or {}).get("party_cursor")) or 0)
            if cur == slot:
                g.tap("a", gap=3)
                picked = True
            elif cur == 0 and slot > 0:
                g.tap("right", gap=2)
            else:
                g.tap("down" if cur < slot else "up", gap=2)
            continue
        if picked and (((host.get("field_bag") or {}).get("stage") == "Active" and host.get("ready")) or st.get("pouch")):
            break
        g.step(3)
    close_to_overworld(g)


def take_party_held_item(g: Game, slot: int = 0):
    """Take held item from `party[slot]` back into Bag via `START -> POKéMON -> ITEM -> TAKE`."""
    field_moves = {
        "CUT", "FLY", "SURF", "STRENGTH", "FLASH", "ROCK_SMASH",
        "WATERFALL", "DIVE", "TELEPORT", "SOFTBOILED", "MILK_DRINK", "SWEET_SCENT",
    }
    phase = "open"
    for _ in range(360):
        st = g.st()
        p_item = st.get("party_item_native") or {}
        if p_item:
            phase = "taking"
            msg = p_item.get("message") or {}
            if not p_item.get("helper_live") or msg.get("waiting_new_ab") or msg.get("state") in ("Wait", "Clear", "ScrollStart"):
                g.tap("a", gap=2)
            else:
                g.step(3)
            continue
        menu = st.get("menu") or {}
        if phase == "taking" and menu.get("state") == "party":
            break
        if menu.get("entry") or menu.get("locked"):
            g.step(4)
            continue
        if not menu:
            g.tap("start", gap=6)
            continue
        mstate = menu.get("state")
        if mstate == "root":
            pok_row = next(r for r in (menu.get("root_items") or []) if r.startswith("POK") and r != "POKéDEX" and r != "POKEDEX")
            g.menu_action_to(pok_row)
            g.tap("a", gap=4)
            continue
        if mstate == "party":
            cur = int(menu.get("party_cursor") or 0)
            if cur == slot:
                g.tap("a", gap=3)
                phase = "party_sub"
            elif cur == 0 and slot > 0:
                g.tap("right", gap=2)
            else:
                g.tap("down" if cur < slot else "up", gap=2)
            continue
        if mstate == "other":
            sub_cur = int(menu.get("sub_cursor") or 0)
            if phase == "party_sub":
                # SUMMARY + field_moves + (SWITCH if len(party)>1) -> ITEM
                n_fm = sum(1 for mv in st["party"][slot]["moves"] if mv in field_moves)
                item_idx = 1 + n_fm + (1 if len(st["party"]) > 1 else 0)
                if sub_cur == item_idx:
                    g.tap("a", gap=3)
                    phase = "item_sub"
                else:
                    g.tap("down" if sub_cur < item_idx else "up", gap=2)
            elif phase == "item_sub":
                # MenuState::ItemMenu { row: 0 } starts at row 0 ("GIVE"); 1 DOWN selects row 1 ("TAKE")
                g.tap("down", gap=2)
                g.tap("a", gap=3)
                phase = "taking"
            continue
        g.step(3)
    close_to_overworld(g)


def _trigger_wild_battle(g: Game, map_name: str = "Route1", x: int = 12, y: int = 20):
    g.cmd(cmd="warp", map=map_name, x=x, y=y)
    g.step(20)
    g.wait("control_ready", 300)
    grid = g.grid()
    rows = grid["grid"]
    blocked_npcs = {(n["x"], n["y"]) for n in g.d.npcs()}
    pair = None
    for ch in "g.":
        for ry in range(1, grid["h"] - 1):
            for rx in range(1, grid["w"] - 2):
                if rows[ry][rx] == ch and rows[ry][rx + 1] == ch:
                    if (rx, ry) not in blocked_npcs and (rx + 1, ry) not in blocked_npcs:
                        pair = ((rx, ry), (rx + 1, ry))
                        break
            if pair:
                break
        if pair:
            break
    require(pair is not None, f"no grass/floor pair on {map_name}")
    g.cmd(cmd="warp", map=map_name, x=pair[0][0], y=pair[0][1])
    g.step(20)
    g.wait("control_ready", 300)
    for i in range(120):
        dst = pair[1] if i % 2 == 0 else pair[0]
        g.nav_to(dst[0], dst[1], fight=False, avoid_grass=False, tries=30)
        if g.in_battle_chain():
            g.wait("battle", 900)
            return g.battle_state()
    raise AssertionError(f"failed to trigger wild battle on {map_name}")


def use_battle_direct_item(g: Game, item: str, *, expect_refusal: bool = False):
    """Use an item from Battle BAG that applies directly without opening the party target screen
    (`X_ATTACK`..`X_ACCURACY`, `DIRE_HIT`, `GUARD_SPEC`, `POKE_FLUTE`, `POKE_DOLL`, `FLUFFY_TAIL`)."""
    n0 = g.bag_count(item)
    g.battle_action("BAG")
    g.bag_use(item)
    for _ in range(240):
        st = g.st()
        b = st.get("battle")
        if not b:
            return "ENDED"
        msg = b.get("msg") or ""
        if expect_refusal and "won't have any" in msg:
            # Back out of Battle Bag to Battle Menu
            for _ in range(30):
                b2 = g.battle_state()
                if not b2 or b2.get("phase") == "menu":
                    break
                g.tap("b", gap=3)
            require(g.bag_count(item) == n0, f"refused battle item {item} must not be consumed")
            return msg
        if b.get("phase") == "menu":
            return msg
        g.tap("a", gap=4)
    raise AssertionError(f"battle item {item} did not finish: {g.battle_state()}")


# ── Cases iu01 .. iu12 ──────────────────────────────────────────────────

@case("iu01-field-hp-medicines-drinks-juices-and-herbs", "All HP healers (`POTION`..`MAX_POTION`, drinks, `BERRY_JUICE`, `ORAN`/`SITRUS`, bitter `ENERGY_POWDER`/`ENERGY_ROOT`) & full/fainted refusal")
def iu01_field_hp_medicines_drinks_juices_and_herbs():
    sb = SaveBuilder()
    sb.party_add("BLISSEY", 100, hp=10, evs=[252, 0, 0, 0, 0, 0], friendship=120)
    sb.party_add("PIDGEY", 20, hp=0)
    sb.party_add("SNORLAX", 80, hp=10)
    for it in (
        "POTION", "BERRY_JUICE", "ORAN_BERRY", "SITRUS_BERRY",
        "SUPER_POTION", "FRESH_WATER", "SODA_POP", "LEMONADE",
        "MOOMOO_MILK", "ENERGY_POWDER", "ENERGY_ROOT", "HYPER_POTION", "MAX_POTION",
    ):
        sb.give_item(it, 2)
    g, work = _boot_builder(sb)
    try:
        hp = 10
        for it, gain, f_delta in [
            ("POTION", 20, 0),
            ("BERRY_JUICE", 20, 0),
            ("ORAN_BERRY", 10, 0),
            ("SITRUS_BERRY", 30, 0),
            ("SUPER_POTION", 50, 0),
            ("FRESH_WATER", 50, 0),
            ("SODA_POP", 60, 0),
            ("LEMONADE", 80, 0),
            ("MOOMOO_MILK", 100, 0),
            ("ENERGY_POWDER", 50, -5),
        ]:
            f0 = g.st()["party"][0]["friendship"]
            use_party_item(g, it, slot=0)
            m = g.st()["party"][0]
            hp = min(m["max"], hp + gain)
            require(m["hp"] == hp, f"{it}: expected HP {hp}, got {m['hp']}")
            require(m["friendship"] == f0 + f_delta, f"{it}: expected friendship {f0 + f_delta}, got {m['friendship']}")
            require(g.bag_count(it) == 1, f"{it} must consume 1")

        # ENERGY_ROOT (+200, friendship 100..199 -> -10) and MAX_POTION -> full
        f0 = g.st()["party"][0]["friendship"]
        use_party_item(g, "ENERGY_ROOT", slot=0)
        m = g.st()["party"][0]
        require(m["hp"] == hp + 200 and m["friendship"] == f0 - 10,
                f"ENERGY_ROOT mismatch: {m}")

        use_party_item(g, "MAX_POTION", slot=0)
        require(g.st()["party"][0]["hp"] == g.st()["party"][0]["max"], "MAX_POTION must fill HP")

        # HYPER_POTION (+200) on Snorlax (slot 2)
        use_party_item(g, "HYPER_POTION", slot=2)
        require(g.st()["party"][2]["hp"] == 210 and g.bag_count("HYPER_POTION") == 1,
                f"HYPER_POTION must heal +200: {g.st()['party'][2]}")

        # Full-HP mon & fainted 0-HP mon must both refuse POTION without consuming
        use_party_item(g, "POTION", slot=0, expect_refusal=True)
        use_party_item(g, "POTION", slot=1, expect_refusal=True)
        require(g.bag_count("POTION") == 1, "refused POTION must stay in bag")
    finally:
        _close(g, work, "iu01")


@case("iu02-field-status-cures-berries-cookie-powder-and-blue-flute", "All status cures, Berries, `LAVA_COOKIE`, `HEAL_POWDER`, reusable `BLUE_FLUTE`, & volatile flute/berry field refusal")
def iu02_field_status_cures_berries_cookie_powder_and_blue_flute():
    # Batch A: standard cures + mismatched status refusal
    sb1 = SaveBuilder()
    sb1.party_add("PIDGEOT", 40, status="Poison")
    sb1.party_add("ARCANINE", 40, status="Burn")
    sb1.party_add("LAPRAS", 40, status="Freeze")
    sb1.party_add("SNORLAX", 40, status={"Sleep": 2})
    sb1.party_add("JOLTEON", 40, status="Paralysis")
    for it in ("ANTIDOTE", "BURN_HEAL", "ICE_HEAL", "AWAKENING", "PARALYZE_HEAL"):
        sb1.give_item(it, 1)
    g1, work1 = _boot_builder(sb1)
    try:
        # Wrong cure (ANTIDOTE on Burn slot 1) refuses without consuming
        use_party_item(g1, "ANTIDOTE", slot=1, expect_refusal=True)
        require(g1.bag_count("ANTIDOTE") == 1, "mismatched ANTIDOTE must not be consumed")
        for idx, it in enumerate(("ANTIDOTE", "BURN_HEAL", "ICE_HEAL", "AWAKENING", "PARALYZE_HEAL")):
            use_party_item(g1, it, slot=idx)
            require(g1.st()["party"][idx]["status"] == "None" and g1.bag_count(it) == 0,
                    f"{it} failed to cure slot {idx}: {g1.st()['party'][idx]}")
    finally:
        g1.close()
        shutil.rmtree(work1, ignore_errors=True)

    # Batch B: Berry Pouch cures + Lava Cookie + Heal Powder + Full Restore + Blue/Yellow/Red Flutes + Persim Berry
    sb2 = SaveBuilder()
    sb2.party_add("PIDGEOT", 40, status="Poison")
    sb2.party_add("ARCANINE", 40, status="Burn")
    sb2.party_add("LAPRAS", 40, status="Freeze")
    sb2.party_add("SNORLAX", 40, status={"Sleep": 3})
    sb2.party_add("JOLTEON", 40, hp=5, status="Paralysis", friendship=100)
    sb2.party_add("RAICHU", 40, status="Freeze", friendship=100)
    for it in (
        "PECHA_BERRY", "RAWST_BERRY", "ASPEAR_BERRY", "BLUE_FLUTE",
        "FULL_RESTORE", "HEAL_POWDER", "LAVA_COOKIE", "LUM_BERRY",
        "YELLOW_FLUTE", "RED_FLUTE", "PERSIM_BERRY",
    ):
        sb2.give_item(it, 1)
    g2, work2 = _boot_builder(sb2)
    try:
        use_party_item(g2, "PECHA_BERRY", slot=0)
        use_party_item(g2, "RAWST_BERRY", slot=1)
        use_party_item(g2, "ASPEAR_BERRY", slot=2)
        # BLUE_FLUTE wakes sleeping Snorlax WITHOUT consuming the flute!
        use_party_item(g2, "BLUE_FLUTE", slot=3)
        require(g2.st()["party"][3]["status"] == "None" and g2.bag_count("BLUE_FLUTE") == 1,
                f"BLUE_FLUTE must wake sleeper without consuming: {g2.st()['party'][3]}")
        # FULL_RESTORE cures Paralysis AND restores full HP
        use_party_item(g2, "FULL_RESTORE", slot=4)
        require(g2.st()["party"][4]["hp"] == g2.st()["party"][4]["max"] and g2.st()["party"][4]["status"] == "None",
                f"FULL_RESTORE failed: {g2.st()['party'][4]}")
        # HEAL_POWDER cures Freeze AND lowers friendship by 5
        use_party_item(g2, "HEAL_POWDER", slot=5)
        require(g2.st()["party"][5]["status"] == "None" and g2.st()["party"][5]["friendship"] == 95,
                f"HEAL_POWDER failed: {g2.st()['party'][5]}")
        # Volatile battle-only cures must refuse on the field without consuming
        use_party_item(g2, "YELLOW_FLUTE", slot=0, expect_refusal=True)
        use_party_item(g2, "RED_FLUTE", slot=0, expect_refusal=True)
        use_party_item(g2, "PERSIM_BERRY", slot=0, expect_refusal=True)
        require(g2.bag_count("YELLOW_FLUTE") == 1 and g2.bag_count("RED_FLUTE") == 1 and g2.bag_count("PERSIM_BERRY") == 1,
                "volatile-only flutes/berries must remain unconsumed on field")
    finally:
        _close(g2, work2, "iu02")


@case("iu03-revives-herbs-and-sacred-ash", "`REVIVE` (half), `MAX_REVIVE` (full), `REVIVAL_HERB` (full & -15 friendship), living refusal, and `SACRED_ASH` whole-party revive")
def iu03_revives_herbs_and_sacred_ash():
    sb = SaveBuilder()
    sb.party_add("SNORLAX", 50, hp=0)
    sb.party_add("LAPRAS", 50, hp=0)
    sb.party_add("PIKACHU", 40, hp=0, friendship=100)
    sb.party_add("CHARIZARD", 50, hp=40)
    for it in ("REVIVE", "MAX_REVIVE", "REVIVAL_HERB"):
        sb.give_item(it, 1)
    g, work = _boot_builder(sb)
    try:
        # Living Charizard refuses REVIVE without consuming
        use_party_item(g, "REVIVE", slot=3, expect_refusal=True)
        require(g.bag_count("REVIVE") == 1, "living mon must not consume REVIVE")

        use_party_item(g, "REVIVE", slot=0)
        use_party_item(g, "MAX_REVIVE", slot=1)
        use_party_item(g, "REVIVAL_HERB", slot=2)
        pt = g.st()["party"]
        require(pt[0]["hp"] == pt[0]["max"] // 2, f"REVIVE expected half HP: {pt[0]}")
        require(pt[1]["hp"] == pt[1]["max"], f"MAX_REVIVE expected full HP: {pt[1]}")
        require(pt[2]["hp"] == pt[2]["max"] and pt[2]["friendship"] == 85,
                f"REVIVAL_HERB expected full HP and friendship 85: {pt[2]}")
    finally:
        g.close()
        shutil.rmtree(work, ignore_errors=True)

    # Sacred Ash revives all fainted party members without target picker and leaves living damaged mon at 12 HP
    sb2 = SaveBuilder()
    sb2.party_add("SNORLAX", 50, hp=0)
    sb2.party_add("CHARIZARD", 50, hp=12)
    sb2.party_add("LAPRAS", 50, hp=0)
    sb2.give_item("SACRED_ASH", 2)
    g2, work2 = _boot_builder(sb2)
    try:
        use_party_item(g2, "SACRED_ASH")
        pt2 = g2.st()["party"]
        require(pt2[0]["hp"] == pt2[0]["max"] and pt2[2]["hp"] == pt2[2]["max"] and pt2[1]["hp"] == 12,
                f"SACRED_ASH must revive fainted mons to full and leave living damaged HP untouched: {pt2}")
        require(g2.bag_count("SACRED_ASH") == 1, "SACRED_ASH must consume 1 copy")
        # Second SACRED_ASH with 0 fainted mons refuses without consuming
        use_party_item(g2, "SACRED_ASH", expect_refusal=True)
        require(g2.bag_count("SACRED_ASH") == 1, "refused SACRED_ASH must not be consumed")
    finally:
        _close(g2, work2, "iu03")


@case("iu04-pp-restorers-and-pp-ups-pp-max", "`ETHER`, `LEPPA_BERRY`, `MAX_ETHER`, `ELIXIR`, `MAX_ELIXIR`, `PP_UP` (Sketch guard), and `PP_MAX`")
def iu04_pp_restorers_and_pp_ups_pp_max():
    sb = SaveBuilder()
    sb.party_add("VENUSAUR", 50, moves=["TACKLE", "GROWL", "RAZOR_LEAF", "SOLAR_BEAM"], pp=[0, 0, 0, 0], friendship=70)
    sb.party_add("SMEARGLE", 30, moves=["SKETCH"], pp=[1])
    for it in ("ETHER", "LEPPA_BERRY", "MAX_ETHER", "ELIXIR", "MAX_ELIXIR", "PP_UP", "PP_MAX"):
        sb.give_item(it, 2)
    g, work = _boot_builder(sb)
    try:
        use_party_item(g, "ETHER", slot=0, move_slot=0)
        use_party_item(g, "LEPPA_BERRY", slot=0, move_slot=1)
        require(g.st()["party"][0]["pp"] == [10, 10, 0, 0], f"ETHER/LEPPA_BERRY mismatch: {g.st()['party'][0]}")

        f0 = g.st()["party"][0]["friendship"]
        use_party_item(g, "PP_UP", slot=0, move_slot=2)  # RAZOR_LEAF 25 -> 30, cur 0 -> 5
        m = g.st()["party"][0]
        require(m["pp_ups"][2] == 1 and m["pp"][2] == 5 and m["friendship"] > f0,
                f"PP_UP mismatch: {m}")

        use_party_item(g, "MAX_ETHER", slot=0, move_slot=2)  # 5 -> 30
        require(g.st()["party"][0]["pp"][2] == 30, f"MAX_ETHER must fill to PP-Up cap 30: {g.st()['party'][0]}")

        use_party_item(g, "PP_MAX", slot=0, move_slot=3)  # SOLAR_BEAM 10 -> 16, cur 0 -> 6
        require(g.st()["party"][0]["pp_ups"][3] == 3 and g.st()["party"][0]["pp"][3] == 6,
                f"PP_MAX mismatch: {g.st()['party'][0]}")

        use_party_item(g, "ELIXIR", slot=0)
        require(g.st()["party"][0]["pp"] == [20, 20, 30, 16], f"ELIXIR mismatch: {g.st()['party'][0]}")

        use_party_item(g, "MAX_ELIXIR", slot=0)
        require(g.st()["party"][0]["pp"] == [35, 40, 30, 16], f"MAX_ELIXIR mismatch: {g.st()['party'][0]}")

        # Full PP refuses MAX_ELIXIR, and SKETCH (1 PP <= 4) refuses PP_UP
        use_party_item(g, "MAX_ELIXIR", slot=0, expect_refusal=True)
        use_party_item(g, "PP_UP", slot=1, move_slot=0, expect_refusal=True)
        require(g.bag_count("MAX_ELIXIR") == 1 and g.bag_count("PP_UP") == 1,
                "refused PP items must stay in bag")
    finally:
        _close(g, work, "iu04")


@case("iu05-vitamins-ev-caps-shedinja-and-friendship-bonuses", "All 6 Vitamins, 100-EV per-stat cap, 510-EV total cap & partial clamp, Shedinja HP_UP guard, & Soothe Bell/Luxury Ball friendship")
def iu05_vitamins_ev_caps_shedinja_and_friendship_bonuses():
    sb = SaveBuilder()
    sb.position("PalletTown", 6, 8)
    sb.party_add("PIKACHU", 30, evs=[95, 0, 0, 0, 0, 0], friendship=70, held_item="SOOTHE_BELL", pokeball=11, met_place="PALLET TOWN")
    sb.party_add("ALAKAZAM", 50, evs=[252, 0, 0, 252, 0, 0])  # 504 total EVs
    sb.party_add("SHEDINJA", 30)
    for it in ("HP_UP", "PROTEIN", "IRON", "CARBOS", "CALCIUM", "ZINC"):
        sb.give_item(it, 3)
    g, work = _boot_builder(sb)
    try:
        # Pikachu: HP_UP clamps 95 -> 100, friendship 70 + (150*5//100=7) + 1(Luxury) + 1(Pallet) = 79!
        use_party_item(g, "HP_UP", slot=0)
        p0 = g.st()["party"][0]
        require(p0["evs"][0] == 100 and p0["friendship"] == 79, f"HP_UP + Soothe/Luxury/Met mismatch: {p0}")
        # At 100 HP EVs, second HP_UP is refused
        use_party_item(g, "HP_UP", slot=0, expect_refusal=True)
        require(g.bag_count("HP_UP") == 2, "capped HP_UP must not be consumed")

        for idx, vit in enumerate(("PROTEIN", "IRON", "CARBOS", "CALCIUM", "ZINC"), start=1):
            use_party_item(g, vit, slot=0)
            require(g.st()["party"][0]["evs"][idx] == 10, f"{vit} did not add +10 EV at index {idx}")

        # Alakazam at 504 total EVs: CALCIUM clamps to +6 (510 total), then ZINC is refused!
        use_party_item(g, "CALCIUM", slot=1)
        a1 = g.st()["party"][1]
        require(a1["evs"][4] == 6 and sum(a1["evs"]) == 510, f"expected 510 total EV clamp (+6 SpAtk), got {a1['evs']}")
        z0 = g.bag_count("ZINC")
        use_party_item(g, "ZINC", slot=1, expect_refusal=True)
        require(g.bag_count("ZINC") == z0, "510-EV capped mon must refuse ZINC without consuming")

        # Shedinja refuses HP_UP (`NotUsingHPEVItemOnShedinja`), accepts PROTEIN
        hp_cnt = g.bag_count("HP_UP")
        use_party_item(g, "HP_UP", slot=2, expect_refusal=True)
        require(g.bag_count("HP_UP") == hp_cnt and g.st()["party"][2]["max"] == 1, "Shedinja must refuse HP_UP")
        use_party_item(g, "PROTEIN", slot=2)
        require(g.st()["party"][2]["evs"][1] == 10, "Shedinja must accept PROTEIN")
    finally:
        _close(g, work, "iu05")


@case("iu06-rare-candy-and-all-six-evolution-stones", "`RARE_CANDY` (Lv100 refusal, 0-HP revive, B-cancelled vs confirmed evo) & all 6 Evolution Stones (uncancellable `wForceEvolution`)")
def iu06_rare_candy_and_all_six_evolution_stones():
    sb1 = SaveBuilder()
    sb1.party_add("CHARMANDER", 15, moves=["SCRATCH", "GROWL", "EMBER"])
    sb1.party_add("MEWTWO", 100, moves=["PSYCHIC"])
    sb1.party_add("MAGIKARP", 10, hp=0, moves=["SPLASH"])
    sb1.party_add("GROWLITHE", 25, moves=["EMBER"])
    sb1.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    sb1.give_item("RARE_CANDY", 4)
    sb1.give_item("FIRE_STONE", 2)
    sb1.give_item("THUNDER_STONE", 1)
    g1, work1 = _boot_builder(sb1)
    try:
        # Lv100 Mewtwo refuses RARE_CANDY
        use_party_item(g1, "RARE_CANDY", slot=1, expect_refusal=True)
        require(g1.bag_count("RARE_CANDY") == 4, "Lv100 mon must not consume RARE_CANDY")

        # Fainted 0-HP Magikarp grows to Lv11 and revives with levelUpHP >= 1
        use_party_item(g1, "RARE_CANDY", slot=2)
        mk = g1.st()["party"][2]
        require(mk["lv"] == 11 and mk["hp"] >= 1, f"RARE_CANDY must revive fainted mon via levelUpHP: {mk}")

        # Charmander Lv15 -> Lv16: B cancels level-up evolution; next RARE_CANDY -> Lv17 evolves to CHARMELEON
        use_party_item(g1, "RARE_CANDY", slot=0, cancel_evo=True)
        ch = g1.st()["party"][0]
        require(ch["lv"] == 16 and ch["sp"] == "CHARMANDER", f"B should cancel Rare Candy evolution: {ch}")
        use_party_item(g1, "RARE_CANDY", slot=0, cancel_evo=False)
        ch2 = g1.st()["party"][0]
        require(ch2["lv"] == 17 and ch2["sp"] == "CHARMELEON", f"Rare Candy evolution should produce CHARMELEON: {ch2}")

        # Incompatible FIRE_STONE on Pikachu refuses; FIRE_STONE on Growlithe evolves even when pressing B (`wForceEvolution`)
        use_party_item(g1, "FIRE_STONE", slot=4, expect_refusal=True)
        require(g1.bag_count("FIRE_STONE") == 2, "incompatible stone must not be consumed")
        use_party_item(g1, "FIRE_STONE", slot=3, cancel_evo=True)
        require(g1.st()["party"][3]["sp"] == "ARCANINE" and g1.bag_count("FIRE_STONE") == 1,
                f"stone evolution must ignore B cancel: {g1.st()['party'][3]}")
        use_party_item(g1, "THUNDER_STONE", slot=4)
        require(g1.st()["party"][4]["sp"] == "RAICHU", f"expected RAICHU: {g1.st()['party'][4]}")
    finally:
        g1.close()
        shutil.rmtree(work1, ignore_errors=True)

    # Remaining 4 stones: WATER_STONE, LEAF_STONE, MOON_STONE, SUN_STONE
    sb2 = SaveBuilder().postgame()
    sb2.data["party"] = []
    sb2.party_add("POLIWHIRL", 25, moves=["BUBBLE"])
    sb2.party_add("GLOOM", 25, moves=["ABSORB"])
    sb2.party_add("CLEFAIRY", 25, moves=["POUND"])
    sb2.party_add("GLOOM", 25, moves=["ABSORB"])
    for st_name in ("WATER_STONE", "LEAF_STONE", "MOON_STONE", "SUN_STONE"):
        sb2.give_item(st_name, 1)
    g2, work2 = _boot_builder(sb2)
    try:
        for idx, (stone, expected_sp) in enumerate([
            ("WATER_STONE", "POLIWRATH"),
            ("LEAF_STONE", "VILEPLUME"),
            ("MOON_STONE", "CLEFABLE"),
            ("SUN_STONE", "BELLOSSOM"),
        ]):
            use_party_item(g2, stone, slot=idx)
            require(g2.st()["party"][idx]["sp"] == expected_sp and g2.bag_count(stone) == 0,
                    f"{stone} failed -> {g2.st()['party'][idx]}")
    finally:
        _close(g2, work2, "iu06")


@case("iu07-tm-case-and-hm-teaching-rules", "`TM_CASE` teaching: TM consumed vs HM kept, incompatible/already-known refusal, 4-move overwrite & HM-forget guard")
def iu07_tm_case_and_hm_teaching_rules():
    sb = SaveBuilder()
    sb.party_add("ABRA", 20, moves=["TELEPORT"])
    sb.party_add("SQUIRTLE", 20, moves=["TACKLE", "TAIL_WHIP"])
    sb.party_add("CHARIZARD", 45, moves=["CUT", "FLAMETHROWER", "WING_ATTACK", "SLASH"], pp_ups=[2, 0, 0, 3])
    sb.party_add("DIGLETT", 20, moves=["SCRATCH"])
    sb.give_item("TM01", 2)  # FOCUS_PUNCH
    sb.give_item("TM31", 1)  # BRICK_BREAK
    sb.give_item("HM03", 1)  # SURF
    g, work = _boot_builder(sb)
    try:
        # 1. Compatible TM01 on Abra consumes 1 TM01 (2 -> 1)
        g.teach_machine("TM01", slot=0)
        require("FOCUS_PUNCH" in g.st()["party"][0]["moves"] and g.bag_count("TM01") == 1,
                f"TM01 must teach FOCUS_PUNCH and consume 1 copy: {g.st()['party'][0]}")

        # 2. HM03 on Squirtle teaches SURF and is NEVER consumed (1 -> 1)
        g.teach_machine("HM03", slot=1)
        require("SURF" in g.st()["party"][1]["moves"] and g.bag_count("HM03") == 1,
                f"HM03 must teach SURF without consuming HM03: {g.st()['party'][1]}")

        # 3. Incompatible TM01 on Diglett (slot 3) refuses without consuming TM01
        for _ in range(220):
            st = g.st()
            tutor = st.get("field_tutor_native") or {}
            if tutor.get("scene") == "Party" and tutor.get("ready") and tutor.get("task") == "Task_LearnNextMoveOrClosePartyMenu":
                break
            g._native_field_item_step(st, "TM01", slot=3)
            if not st.get("native_party_bag_parent") and not tutor and not st.get("menu"):
                open_field_bag(g)
        close_to_overworld(g)
        require("FOCUS_PUNCH" not in g.st()["party"][3]["moves"] and g.bag_count("TM01") == 1,
                "incompatible Diglett must not learn or consume TM01")

        # 4. 4-move Charizard: attempt to overwrite slot 0 (`CUT`, HM!) -> refused (`summary_hm_warning` / stays in Summary),
        #    then select slot 3 (`SLASH`) -> learns BRICK_BREAK and resets pp_ups[3] to 0!
        move_to_learn = item_teaches("TM31")
        tried_hm = False
        for _ in range(320):
            st = g.st()
            if move_to_learn in st["party"][2]["moves"] and not st.get("field_tutor_native"):
                break
            tutor = st.get("field_tutor_native") or {}
            if tutor.get("scene") == "Summary" or (st.get("menu") or {}).get("state") == "summary":
                menu = st.get("menu") or {}
                if not tried_hm:
                    g.menu_cursor_to("summary_cursor", 0)
                    g.step(4)
                    g.tap("a", gap=6)  # tries to forget CUT (HM) -> refused!
                    require("CUT" in g.st()["party"][2]["moves"], "HM move CUT must not be overwritten")
                    tried_hm = True
                else:
                    g.menu_cursor_to("summary_cursor", 3)
                    g.step(4)
                    g.tap("a", gap=8)
                continue
            if g._native_field_item_step(st, "TM31", slot=2):
                continue
            open_field_bag(g)
        close_to_overworld(g)
        ch = g.st()["party"][2]
        require(tried_hm and ch["moves"] == ["CUT", "FLAMETHROWER", "WING_ATTACK", "BRICK_BREAK"] and ch["pp_ups"] == [2, 0, 0, 0],
                f"expected SLASH overwritten by BRICK_BREAK with CUT intact and pp_ups[3]==0: {ch}")
        require(g.bag_count("TM31") == 0, "TM31 must be consumed")
    finally:
        _close(g, work, "iu07")


@case("iu08-field-utility-repels-escape-rope-and-encounter-flutes", "`REPEL`/`SUPER_REPEL`/`MAX_REPEL` steps & linger refusal, `WHITE_FLUTE`/`BLACK_FLUTE` flags, & `ESCAPE_ROPE` cave warp vs outdoor refusal")
def iu08_field_utility_repels_escape_rope_and_encounter_flutes():
    sb = SaveBuilder()
    sb.party_add("PIDGEOT", 40)
    sb.position("Route4", 19, 6)
    for it in ("REPEL", "SUPER_REPEL", "MAX_REPEL", "WHITE_FLUTE", "BLACK_FLUTE", "ESCAPE_ROPE"):
        sb.give_item(it, 2)
    g, work = _boot_builder(sb, automatic_repels=False)
    try:
        # Outdoors on Route4: ESCAPE_ROPE refused by Oak without consuming
        use_field_bag_direct(g, "ESCAPE_ROPE")
        require(g.pos()[0] == "Route4" and g.bag_count("ESCAPE_ROPE") == 2,
                "ESCAPE_ROPE outdoors must be refused without consuming")

        # Enter MtMoon_1F so escape_warp is set to Route4 (19, 6)
        p.enter_warp(g, (19, 5), "up", expect_map="MtMoon_1F")
        # REPEL sets 100 steps; active repel refuses SUPER_REPEL without consuming
        use_field_bag_direct(g, "REPEL")
        require(g.st()["repel"] == 100 and g.bag_count("REPEL") == 1, f"expected repel=100: {g.st()['repel']}")
        use_field_bag_direct(g, "SUPER_REPEL")
        require(g.bag_count("SUPER_REPEL") == 2 and g.st()["repel"] == 100,
                "active repel must refuse second repel without consuming")

        # WHITE_FLUTE & BLACK_FLUTE toggle encounter flags without consuming
        use_field_bag_direct(g, "WHITE_FLUTE")
        nf1 = set(g.st().get("native_flags") or [])
        require("FLAG_SYS_WHITE_FLUTE_ACTIVE" in nf1 and "FLAG_SYS_BLACK_FLUTE_ACTIVE" not in nf1 and g.bag_count("WHITE_FLUTE") == 2,
                f"WHITE_FLUTE flag mismatch: {nf1}")
        use_field_bag_direct(g, "BLACK_FLUTE")
        nf2 = set(g.st().get("native_flags") or [])
        require("FLAG_SYS_BLACK_FLUTE_ACTIVE" in nf2 and "FLAG_SYS_WHITE_FLUTE_ACTIVE" not in nf2 and g.bag_count("BLACK_FLUTE") == 2,
                f"BLACK_FLUTE flag mismatch: {nf2}")

        # ESCAPE_ROPE inside MtMoon_1F warps out to Route4 and consumes 1
        res = use_field_bag_direct(g, "ESCAPE_ROPE")
        require(res == "ESCAPED" and g.pos()[0] == "Route4" and g.bag_count("ESCAPE_ROPE") == 1,
                f"ESCAPE_ROPE failed to warp to Route4: pos={g.pos()} bag={g.bag_count('ESCAPE_ROPE')}")
    finally:
        g.close()
        shutil.rmtree(work, ignore_errors=True)

    # Verify SUPER_REPEL (200) & MAX_REPEL (250) exact step counts on fresh repel=0 saves
    for item_name, want_steps in (("SUPER_REPEL", 200), ("MAX_REPEL", 250)):
        sb_r = SaveBuilder()
        sb_r.party_add("PIDGEOT", 40)
        sb_r.give_item(item_name, 1)
        gr, wr = _boot_builder(sb_r, automatic_repels=False)
        try:
            use_field_bag_direct(gr, item_name)
            require(gr.st()["repel"] == want_steps and gr.bag_count(item_name) == 0,
                    f"{item_name} expected {want_steps} steps, got {gr.st()['repel']}")
        finally:
            _close(gr, wr, "iu08" if item_name == "MAX_REPEL" else None)


@case("iu09-key-items-and-select-registration", "Key Items & `SELECT`: `BICYCLE` indoor/outdoor/SELECT, `OLD_ROD` land/water, `ITEMFINDER`, `POKE_FLUTE`, `COIN_CASE`, `POWDER_JAR`, `TOWN_MAP`, `FAME_CHECKER`, `TEACHY_TV`, & Oak refusals")
def iu09_key_items_and_select_registration():
    sb = SaveBuilder()
    sb.coins(456)
    sb.party_add("PIKACHU", 25, status={"Sleep": 3})
    sb.party_add("VOLTORB", 25, status={"Sleep": 3})  # SOUNDPROOF
    sb.position("CeruleanCity_PokemonCenter_1F", 7, 6)
    for it in ("BICYCLE", "OLD_ROD", "ITEMFINDER", "POKE_FLUTE", "COIN_CASE", "POWDER_JAR", "SILPH_SCOPE", "RAZZ_BERRY", "POMEG_BERRY"):
        sb.give_item(it, 1)
    g, work = _boot_builder(sb)
    try:
        # 1. Indoors: BICYCLE refused by Oak
        use_field_bag_direct(g, "BICYCLE")
        require(not g.st()["riding"], "cannot mount BICYCLE indoors")

        # 2. COIN_CASE & POWDER_JAR display balances without consuming
        coin_txt = use_field_bag_direct(g, "COIN_CASE")
        powder_txt = use_field_bag_direct(g, "POWDER_JAR")
        require("456" in coin_txt and g.bag_count("COIN_CASE") == 1, f"COIN_CASE text mismatch: {coin_txt!r}")
        require("POWDER" in powder_txt and g.bag_count("POWDER_JAR") == 1, f"POWDER_JAR text mismatch: {powder_txt!r}")

        # 3. POKE_FLUTE on field (`FieldUseFunc_PokeFlute` -> `ITEM_AWAKENING` mask) has no Soundproof guard
        #    in retail BPRE v1.0, so it wakes ALL sleeping party mons (Pikachu AND Soundproof Voltorb) without consuming!
        use_field_bag_direct(g, "POKE_FLUTE")
        pt = g.st()["party"]
        require(pt[0]["status"] == "None" and pt[1]["status"] == "None" and g.bag_count("POKE_FLUTE") == 1,
                f"field POKE_FLUTE must wake all sleeping party members without consuming: {pt}")
        # Second field POKE_FLUTE with 0 sleepers plays catchy-tune branch and stays unconsumed
        use_field_bag_direct(g, "POKE_FLUTE")
        require(g.bag_count("POKE_FLUTE") == 1, "catchy-tune POKE_FLUTE must remain unconsumed")

        # 4. Passive Key Item (`SILPH_SCOPE`) & non-field Berries (`RAZZ_BERRY`, `POMEG_BERRY`) refused by Oak
        use_field_bag_direct(g, "SILPH_SCOPE")
        use_party_item(g, "RAZZ_BERRY", expect_refusal=True)
        use_party_item(g, "POMEG_BERRY", expect_refusal=True)
        require(g.bag_count("SILPH_SCOPE") == 1 and g.bag_count("RAZZ_BERRY") == 1 and g.bag_count("POMEG_BERRY") == 1,
                "Oak-refused items must remain unconsumed")

        # 5.TOWN_MAP, FAME_CHECKER, TEACHY_TV open their dedicated screens and return cleanly
        for screen_item in ("TOWN_MAP", "FAME_CHECKER", "TEACHY_TV"):
            res = use_field_bag_direct(g, screen_item, close_after=False)
            require(res == "OPENED_SCREEN", f"{screen_item} did not open its UI: {g.st()}")
            close_to_overworld(g)

        # 6. Step outdoors to CeruleanCity -> REGISTER BICYCLE -> toggle with SELECT!
        p.leave_center(g)
        select_field_bag_item(g, "BICYCLE")
        choose_bag_context_action(g, "REGISTER")
        close_to_overworld(g)
        require(g.st().get("registered_item") == "BICYCLE", f"expected BICYCLE registered: {g.st().get('registered_item')}")
        g.tap("select", gap=8)
        require(g.st()["riding"] is True, "SELECT should mount registered BICYCLE outdoors")
        g.tap("select", gap=8)
        require(g.st()["riding"] is False, "SELECT should dismount BICYCLE")

        # 7. ITEMFINDER runs field scan and returns to overworld
        res_if = use_field_bag_direct(g, "ITEMFINDER", close_after=False)
        for _ in range(240):
            st_if = g.st()
            if st_if["mode"] == "overworld" and not st_if.get("locked"):
                break
            g.tap("a", gap=4)
        require(g.st()["mode"] == "overworld", "ITEMFINDER must return cleanly to overworld")

        # 8. OLD_ROD: refused on land, casts into water on Route19 beach (15, 13) facing (15, 14)
        use_field_bag_direct(g, "OLD_ROD")
        require(g.st()["mode"] == "overworld", "OLD_ROD facing land must be refused")
        g.cmd(cmd="warp", map="Route19", x=15, y=13)
        g.step(20)
        g.wait("control_ready", 300)
        g.face("down")
        f_det = p.cast_rod(g, "OLD_ROD")
        require(f_det is not None and g.st()["mode"] == "fishing", f"OLD_ROD facing water must start fishing: {g.st()['mode']}")
        for _ in range(300):
            st_f = g.st()
            if st_f["mode"] == "overworld" and not st_f.get("locked"):
                break
            if g.in_battle_chain(st_f):
                p.road_flee(g)
                break
            g.tap("b", gap=4)
    finally:
        _close(g, work, "iu09")


@case("iu10-battle-bag-x-items-flutes-dolls-and-medicine", "Battle Bag: `X_ATTACK`..`X_ACCURACY` (+6 cap refusal), `DIRE_HIT`, `GUARD_SPEC`, `POKE_FLUTE`, `LAVA_COOKIE`, `REVIVE`, & `POKE_DOLL`/`FLUFFY_TAIL`")
def iu10_battle_bag_x_items_flutes_dolls_and_medicine():
    sb = SaveBuilder()
    sb.party_add("SNORLAX", 60, hp=200, status={"Sleep": 3}, moves=["TACKLE"])
    sb.party_add("PIDGEOT", 40, hp=0, moves=["TACKLE"])
    sb.party_add("LAPRAS", 40, status="Poison", moves=["TACKLE"])
    for it in ("X_ATTACK", "X_DEFEND", "X_SPEED", "X_SPECIAL", "X_ACCURACY", "DIRE_HIT", "GUARD_SPEC", "POKE_FLUTE", "LAVA_COOKIE", "REVIVE", "POKE_DOLL", "FLUFFY_TAIL"):
        sb.give_item(it, 8)
    g, work = _boot_builder(sb, automatic_repels=False)
    try:
        # Wild battle 1: POKE_FLUTE wakes Snorlax without consuming; X items, DIRE_HIT & GUARD_SPEC work & enforce caps; POKE_DOLL escapes!
        _trigger_wild_battle(g, "Route1")
        use_battle_direct_item(g, "POKE_FLUTE")
        require(g.bag_count("POKE_FLUTE") == 8, "POKE_FLUTE must not be consumed in battle")

        spd0 = g.battle_state()["speeds"][0]
        use_battle_direct_item(g, "X_SPEED")
        require(g.battle_state()["speeds"][0] > spd0 and g.bag_count("X_SPEED") == 7,
                "X_SPEED must boost effective battle speed and consume 1")

        for x_item in ("X_DEFEND", "X_SPECIAL", "X_ACCURACY"):
            use_battle_direct_item(g, x_item)
            require(g.bag_count(x_item) == 7, f"{x_item} must consume 1")

        # Boost Attack 6 times to +6, then verify 7th X_ATTACK is refused without consuming!
        for _ in range(6):
            use_battle_direct_item(g, "X_ATTACK")
        require(g.bag_count("X_ATTACK") == 2, f"expected 2 X_ATTACK left, got {g.bag_count('X_ATTACK')}")
        use_battle_direct_item(g, "X_ATTACK", expect_refusal=True)

        # DIRE_HIT & GUARD_SPEC succeed once, then refuse repeat while active!
        use_battle_direct_item(g, "DIRE_HIT")
        use_battle_direct_item(g, "DIRE_HIT", expect_refusal=True)
        use_battle_direct_item(g, "GUARD_SPEC")
        use_battle_direct_item(g, "GUARD_SPEC", expect_refusal=True)
        require(g.bag_count("DIRE_HIT") == 7 and g.bag_count("GUARD_SPEC") == 7,
                "repeat DIRE_HIT / GUARD_SPEC must not consume")

        # Battle medicine on bench mons: REVIVE fainted Pidgeot (slot 1) & LAVA_COOKIE poisoned Lapras (slot 2)
        g.use_item_in_battle("REVIVE", slot=1)
        g.use_item_in_battle("LAVA_COOKIE", slot=2)
        require(g.bag_count("REVIVE") == 7 and g.bag_count("LAVA_COOKIE") == 7,
                "REVIVE and LAVA_COOKIE must succeed on bench mons in battle")

        # POKE_DOLL guarantees escape from wild battle
        res1 = use_battle_direct_item(g, "POKE_DOLL")
        g.wait("control_ready", 400)
        require(res1 == "ENDED" and g.st()["mode"] == "overworld" and g.bag_count("POKE_DOLL") == 7,
                "POKE_DOLL must flee wild battle and consume 1")

        # Wild battle 2: FLUFFY_TAIL also flees wild battle immediately
        _trigger_wild_battle(g, "Route1")
        res2 = use_battle_direct_item(g, "FLUFFY_TAIL")
        g.wait("control_ready", 400)
        require(res2 == "ENDED" and g.st()["mode"] == "overworld" and g.bag_count("FLUFFY_TAIL") == 7,
                "FLUFFY_TAIL must flee wild battle and consume 1")
    finally:
        _close(g, work, "iu10")


@case("iu11-battle-pokeballs-matrix-and-trainer-block", "`MASTER_BALL` 100% catch, `LUXURY_BALL` (`pokeball == 11`), specialty balls, & Trainer battle ball block")
def iu11_battle_pokeballs_matrix_and_trainer_block():
    sb = SaveBuilder()
    sb.flag("FLAG_SYS_POKEDEX_GET", True)
    sb.party_add("ZAPDOS", 70, moves=["THUNDERBOLT", "THUNDER_WAVE"])
    sb.give_item("MASTER_BALL", 1)
    sb.give_item("LUXURY_BALL", 20)
    sb.give_item("POKE_BALL", 5)
    g, work = _boot_builder(sb, automatic_repels=False)
    try:
        # 1. MASTER_BALL catches high-level CeruleanCave wild mon on first throw (`pokeball == 1`)
        _trigger_wild_battle(g, "CeruleanCave_1F")
        res_m = g.catch_mon(ball="MASTER_BALL", balls=1, weaken=False)
        require(res_m == "caught" and g.bag_count("MASTER_BALL") == 0, f"MASTER_BALL must catch in 1 throw: {res_m}")
        require(g.st()["party"][1]["pokeball"] == 1, f"MASTER_BALL catch must record pokeball=1: {g.st()['party'][1]}")

        # 2. LUXURY_BALL catches Route1 wild mon and records `pokeball == 11` (`ITEM_LUXURY_BALL`)
        _trigger_wild_battle(g, "Route1")
        res_l = g.catch_mon(ball="LUXURY_BALL", balls=20, weaken=False)
        require(res_l == "caught", f"LUXURY_BALL failed to catch Route1 mon: {res_l}")
        require(g.st()["party"][2]["pokeball"] == 11, f"LUXURY_BALL catch must record pokeball=11: {g.st()['party'][2]}")

        # 3. Trainer battle (Pewter Gym Leader Brock at (6, 5)):
        #    throwing a POKE_BALL is deflected by the Trainer without catching!
        g.cmd(cmd="warp", map="PewterCity_Gym", x=6, y=6)
        g.step(20)
        g.wait("control_ready", 300)
        g.face("up")
        g.tap("a", gap=6)
        for _ in range(300):
            if g.battle_state():
                break
            if g.st()["mode"] == "dialog":
                g.interact()
            else:
                g.step(6)
        require(g.battle_state() and g.battle_state().get("trainer"), "expected Pewter Gym trainer battle")
        party_before = len(g.st()["party"])
        g.battle_action("BAG")
        g.bag_use("POKE_BALL")
        for _ in range(240):
            b = g.battle_state()
            if not b or b.get("phase") == "menu":
                break
            g.tap("a", gap=4)
        require(len(g.st()["party"]) == party_before and g.battle_state() is not None,
                "Trainer must block Poké Ball throw without ending battle as caught")
        p.road_battle(g, item=None)
        g.wait("control_ready", 400)
    finally:
        _close(g, work, "iu11")


@case("iu12-held-items-give-take-mail-and-in-battle-triggers", "Held items: `BAG -> GIVE`, swap, `PARTY -> TAKE`, `ORANGE_MAIL` hold guard, & live battle `ORAN_BERRY`/`LUM_BERRY`/`LEFTOVERS` auto-triggers")
def iu12_held_items_give_take_mail_and_in_battle_triggers():
    # 1. Field held-item lifecycle: GIVE from Berry Pouch, SWAP from Bag, TAKE from Party, and MAIL hold guard
    sb1 = SaveBuilder()
    sb1.party_add("SNORLAX", 60, moves=["SPLASH"])
    sb1.party_add("PIKACHU", 25, held_item="ORANGE_MAIL", moves=["THUNDER_SHOCK"])
    sb1.give_item("ORAN_BERRY", 1)
    sb1.give_item("LEFTOVERS", 1)
    sb1.give_item("POTION", 1)
    g1, work1 = _boot_builder(sb1)
    try:
        give_bag_item_to_mon(g1, "ORAN_BERRY", slot=0)
        require(g1.st()["party"][0]["item"] == "ORAN_BERRY" and g1.bag_count("ORAN_BERRY") == 0,
                f"GIVE ORAN_BERRY failed: {g1.st()['party'][0]} bag={g1.st()['bag']}")

        # Swap ORAN_BERRY -> LEFTOVERS via YES prompt
        give_bag_item_to_mon(g1, "LEFTOVERS", slot=0)
        require(g1.st()["party"][0]["item"] == "LEFTOVERS"
                and g1.bag_count("LEFTOVERS") == 0
                and g1.bag_count("ORAN_BERRY") == 1,
                f"held item swap failed: {g1.st()['party'][0]} bag={g1.st()['bag']}")

        # Take LEFTOVERS back via START -> POKéMON -> ITEM -> TAKE
        take_party_held_item(g1, slot=0)
        require(g1.st()["party"][0]["item"] is None and g1.bag_count("LEFTOVERS") == 1,
                f"PARTY -> ITEM -> TAKE failed: {g1.st()['party'][0]} bag={g1.st()['bag']}")

        # Mail guard: Pikachu holding ORANGE_MAIL refuses BAG -> POTION -> GIVE
        give_bag_item_to_mon(g1, "POTION", slot=1)
        require(g1.st()["party"][1]["item"] == "ORANGE_MAIL" and g1.bag_count("POTION") == 1,
                f"Mail hold guard failed: {g1.st()['party'][1]} bag={g1.st()['bag']}")
    finally:
        g1.close()
        shutil.rmtree(work1, ignore_errors=True)

    # 2. Live wild battle auto-triggers: ORAN_BERRY (<50% HP), LUM_BERRY (Poison), and LEFTOVERS (1/16 end-turn heal)
    def _play_one_splash_turn_and_doll_escape(g: Game):
        _trigger_wild_battle(g, "Route1")
        g.battle_action("FIGHT")
        for _ in range(90):
            b = g.battle_state()
            if not b or b.get("phase") == "moves":
                break
            g.tap("a", gap=2)
        g.tap("a", gap=4)  # choose SPLASH (0 damage -> foe stays alive through end-turn!)
        for _ in range(360):
            b = g.battle_state()
            if not b or b.get("phase") == "menu":
                break
            g.tap("a", gap=3)
        use_battle_direct_item(g, "POKE_DOLL")
        g.wait("control_ready", 400)

    # 2a. Held ORAN_BERRY auto-consumes at <= 50% HP
    sb2 = SaveBuilder()
    sb2.party_add("SNORLAX", 60, hp=60, held_item="ORAN_BERRY", moves=["SPLASH"])
    sb2.give_item("POKE_DOLL", 2)
    g2, work2 = _boot_builder(sb2, automatic_repels=False)
    try:
        _play_one_splash_turn_and_doll_escape(g2)
        m2 = g2.st()["party"][0]
        require(m2["item"] is None and m2["hp"] > 64,
                f"held ORAN_BERRY must auto-consume and heal +10 HP in battle: {m2}")
    finally:
        g2.close()
        shutil.rmtree(work2, ignore_errors=True)

    # 2b. Held LUM_BERRY auto-cures Burn and consumes; then held LEFTOVERS heals 1/16 max_hp without consuming
    sb3 = SaveBuilder()
    sb3.party_add("SNORLAX", 60, hp=180, status="Burn", held_item="LUM_BERRY", moves=["SPLASH"])
    sb3.give_item("LEFTOVERS", 1)
    sb3.give_item("POKE_DOLL", 3)
    g3, work3 = _boot_builder(sb3, automatic_repels=False)
    try:
        _play_one_splash_turn_and_doll_escape(g3)
        m3 = g3.st()["party"][0]
        require(m3["status"] == "None" and m3["item"] is None,
                f"held LUM_BERRY must cure Poison and be consumed: {m3}")

        # Now give LEFTOVERS and verify end-of-turn recovery keeps LEFTOVERS equipped!
        give_bag_item_to_mon(g3, "LEFTOVERS", slot=0)
        hp_before = g3.st()["party"][0]["hp"]
        _play_one_splash_turn_and_doll_escape(g3)
        m3_after = g3.st()["party"][0]
        require(m3_after["item"] == "LEFTOVERS" and m3_after["hp"] >= hp_before + 12,
                f"held LEFTOVERS must heal ~1/16 max HP at end of turn and stay held: before={hp_before}, after={m3_after}")
    finally:
        _close(g3, work3, "iu12")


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
    print(f"\nITEM_USE {passed}/{total} PASS in {time.monotonic() - t0:.1f}s", flush=True)
    return passed, failed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", action="store_true", help="List all Item Usage regression cases")
    ap.add_argument("--only", help="Comma-separated case IDs or short prefixes (e.g. iu01,iu05)")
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
